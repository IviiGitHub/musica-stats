<script setup>
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue'
import Ajustes from './Ajustes.vue'
import Calendario from './Calendario.vue'
import Filtros from './Filtros.vue'
import Inicio from './Inicio.vue'
import Rankings from './Rankings.vue'
import Soles from './Soles.vue'
import { getCurrent, onOpenUrl } from '@tauri-apps/plugin-deep-link'
import { cerrarSesion, leerCuenta, sincronizarAhora, terminarSesion, tocaSincronizar, usuario } from './listenbrainz'
import { tema } from './temas'

const SIN_FILTROS = { anio: null, plataforma: null, salteadas: false, puestos: 10 }

const seccion = ref('inicio')
const general = ref(null)
const inicio = ref(null)
const inicioDesde = ref(null)
const PERIODOS = [
  ['semana', 'Semana'],
  ['mes', '1 mes'],
  ['trimestre', '3 meses'],
  ['todo', 'Todo'],
]
const periodo = ref('semana')
const filtrado = ref(null)
const filtros = reactive({ ...SIN_FILTROS })
const verFiltros = ref(false)
const ocupado = ref(false)
const progreso = ref(null)
const error = ref('')
const aviso = ref('')

const filtrosActivos = computed(
  () => [filtros.anio, filtros.plataforma, filtros.salteadas].filter(Boolean).length,
)

async function conEspera(tarea) {
  ocupado.value = true
  error.value = ''
  aviso.value = ''
  try {
    await tarea()
  } catch (e) {
    error.value = String(e)
  } finally {
    ocupado.value = false
    progreso.value = null
  }
}

// La semana va de lunes a domingo; los meses, desde el mismo día de hace uno o tres.
// Todo en la hora del teléfono.
function desdeDe(cual) {
  if (cual === 'todo') return null
  const dia = new Date()
  dia.setHours(0, 0, 0, 0)
  if (cual === 'semana') {
    dia.setDate(dia.getDate() - ((dia.getDay() + 6) % 7))
  } else {
    const numero = dia.getDate()
    dia.setDate(1)
    dia.setMonth(dia.getMonth() - (cual === 'mes' ? 1 : 3))
    // Si ese mes es más corto (31 de marzo → febrero), se usa su último día.
    const ultimo = new Date(dia.getFullYear(), dia.getMonth() + 1, 0).getDate()
    dia.setDate(Math.min(numero, ultimo))
  }
  return dia.getTime()
}

async function cargar() {
  const desde = desdeDe(periodo.value)
  const todo = await invoke('resumen', { ...SIN_FILTROS, puestos: 1 })
  const delPeriodo = desde ? await invoke('resumen', {
        ...SIN_FILTROS,
        desde,
        desfase: -new Date().getTimezoneOffset(),
        puestos: 1,
      }) : todo
  const conFiltros = await invoke('resumen', { ...filtros, desde })
  // Se asignan juntos: la pantalla aparece con `general` y necesita los otros dos.
  general.value = todo
  inicio.value = delPeriodo
  inicioDesde.value = desde
  filtrado.value = conFiltros
}

function elegirPeriodo(cual) {
  periodo.value = cual
  // El año solo se puede filtrar sobre todo el historial.
  if (cual !== 'todo') filtros.anio = null
  conEspera(cargar)
}

function aplicar(nuevos) {
  Object.assign(filtros, nuevos)
  verFiltros.value = false
  conEspera(cargar)
}

const importar = () =>
  conEspera(async () => {
    try {
      const archivos = await invoke('importar')
      if (archivos) aviso.value = `Archivos importados: ${archivos}`
    } finally {
      await cargar()
    }
  })

const sincronizar = (avisarSiNoHayNada) =>
  conEspera(async () => {
    const nuevas = await sincronizarAhora()
    if (nuevas) await cargar()
    if (nuevas || avisarSiNoHayNada) aviso.value = `Escuchas nuevas: ${nuevas}`
  })

const iniciarSesion = () => conEspera(() => invoke('iniciar_sesion'))
const salir = () => conEspera(cerrarSesion)

// El navegador vuelve a la app con un enlace que trae el resultado del inicio de sesión.
async function volverDeSesion(enlaces) {
  for (const enlace of enlaces ?? []) {
    try {
      if (await terminarSesion(enlace)) sincronizar(true)
    } catch (e) {
      error.value = String(e)
    }
  }
}

let dejarDeEscuchar
let dejarDeRecibir
onMounted(async () => {
  // Primero se muestra lo guardado; la sincronización necesita internet y puede tardar.
  conEspera(cargar).then(async () => {
    await leerCuenta()
    // Si Android cerró la app durante el inicio de sesión, el enlace llega al abrirla.
    await volverDeSesion(await getCurrent())
    // Al abrir, como mucho una vez cada 10 minutos, para no cargar al servidor.
    if (usuario.value && tocaSincronizar()) sincronizar(false)
  })
  dejarDeRecibir = await onOpenUrl(volverDeSesion)
  dejarDeEscuchar = await listen('progreso', ({ payload }) => {
    progreso.value = payload
    seccion.value = 'ajustes'
  })
})
onUnmounted(() => {
  dejarDeEscuchar?.()
  dejarDeRecibir?.()
})
</script>

<template>
  <Soles v-if="tema.startsWith('argentium')" />
  <main>
    <p v-if="error" class="mensaje error" role="alert">{{ error }}</p>
    <p v-if="aviso" class="mensaje" role="status">{{ aviso }}</p>
    <p v-if="ocupado && !progreso" class="mensaje suave">Cargando…</p>

    <template v-if="general">
      <div v-if="(seccion === 'inicio' || seccion === 'rankings') && general.total" class="periodo">
        <button
          v-for="[id, nombre] in PERIODOS"
          :key="id"
          :aria-pressed="periodo === id"
          @click="elegirPeriodo(id)"
        >
          {{ nombre }}
        </button>
      </div>
      <Inicio
        v-if="seccion === 'inicio'"
        :resumen="inicio"
        :historial="general"
        :desde="inicioDesde"
        :periodo="periodo"
        :ocupado="ocupado"
        @importar="importar"
      />
      <Rankings
        v-else-if="seccion === 'rankings'"
        :resumen="filtrado"
        :filtros-activos="filtrosActivos"
        :periodo="periodo"
        @filtros="verFiltros = true"
        @limpiar="aplicar(SIN_FILTROS)"
      />
      <Calendario v-else-if="seccion === 'calendario'" :ultima="general.ultima" />
      <Ajustes
        v-else
        :registros="general.total"
        :progreso="progreso"
        :ocupado="ocupado"
        @importar="importar"
        @iniciar="iniciarSesion"
        @salir="salir"
        @sincronizar="sincronizar(true)"
      />
    </template>
  </main>

  <nav>
    <button
      v-for="[id, nombre] in [['inicio', 'Inicio'], ['rankings', 'Rankings'], ['calendario', 'Calendario'], ['ajustes', 'Ajustes']]"
      :key="id"
      :aria-pressed="seccion === id"
      @click="seccion = id"
    >
      {{ nombre }}
    </button>
  </nav>

  <Filtros
    v-if="verFiltros"
    :filtros="filtros"
    :anios="general.anios"
    :con-anio="periodo === 'todo'"
    @aplicar="aplicar"
    @cerrar="verFiltros = false"
  />
</template>

<style scoped>
main {
  max-width: 30rem;
  margin: 0 auto;
  padding: calc(1.25rem + env(safe-area-inset-top)) 1.25rem
    calc(5.5rem + env(safe-area-inset-bottom));
}
.mensaje {
  margin-bottom: 0.75rem;
}
.periodo {
  display: flex;
  gap: 0.35rem;
  margin-bottom: 0.5rem;
}
.periodo button {
  flex: 1;
  padding-inline: 0.25rem;
}
.periodo button[aria-pressed='true'] {
  background: var(--acento-fondo);
}
.error {
  color: var(--peligro);
}
nav {
  position: fixed;
  inset: auto 0 0 0;
  display: flex;
  justify-content: center;
  gap: 0.25rem;
  padding: 0.6rem 0.5rem calc(0.6rem + env(safe-area-inset-bottom));
  background: var(--fondo);
  border-top: 1px solid var(--borde);
}
nav button {
  flex: 1;
  max-width: 9rem;
  padding-inline: 0.25rem;
  border-color: transparent;
  background: none;
}
nav button[aria-pressed='true'] {
  background: var(--acento-fondo);
}
</style>
