<script setup>
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { computed, onMounted, onUnmounted, reactive, ref } from 'vue'
import Ajustes from './Ajustes.vue'
import Filtros from './Filtros.vue'
import Inicio from './Inicio.vue'
import Rankings from './Rankings.vue'
import Soles from './Soles.vue'
import { tema } from './temas'

const SIN_FILTROS = { anio: null, plataforma: null, salteadas: false, puestos: 10 }

const seccion = ref('inicio')
const general = ref(null)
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

async function cargar() {
  general.value = await invoke('resumen', { ...SIN_FILTROS, puestos: 1 })
  filtrado.value = await invoke('resumen', { ...filtros })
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

let dejarDeEscuchar
onMounted(async () => {
  conEspera(cargar)
  dejarDeEscuchar = await listen('progreso', ({ payload }) => {
    progreso.value = payload
    seccion.value = 'ajustes'
  })
})
onUnmounted(() => dejarDeEscuchar?.())
</script>

<template>
  <Soles v-if="tema.startsWith('argentium')" />
  <main>
    <p v-if="error" class="mensaje error" role="alert">{{ error }}</p>
    <p v-if="aviso" class="mensaje" role="status">{{ aviso }}</p>
    <p v-if="ocupado && !progreso" class="mensaje suave">Cargando…</p>

    <template v-if="general">
      <Inicio
        v-if="seccion === 'inicio'"
        :resumen="general"
        :ocupado="ocupado"
        @importar="importar"
      />
      <Rankings
        v-else-if="seccion === 'rankings'"
        :resumen="filtrado"
        :filtros-activos="filtrosActivos"
        @filtros="verFiltros = true"
        @limpiar="aplicar(SIN_FILTROS)"
      />
      <Ajustes
        v-else
        :registros="general.total"
        :progreso="progreso"
        :ocupado="ocupado"
        @importar="importar"
      />
    </template>
  </main>

  <nav>
    <button
      v-for="[id, nombre] in [['inicio', 'Inicio'], ['rankings', 'Rankings'], ['ajustes', 'Ajustes']]"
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
.error {
  color: var(--peligro);
}
nav {
  position: fixed;
  inset: auto 0 0 0;
  display: flex;
  justify-content: center;
  gap: 0.5rem;
  padding: 0.6rem 1rem calc(0.6rem + env(safe-area-inset-bottom));
  background: var(--fondo);
  border-top: 1px solid var(--borde);
}
nav button {
  flex: 1;
  max-width: 9rem;
  border-color: transparent;
  background: none;
}
nav button[aria-pressed='true'] {
  background: var(--acento-fondo);
}
</style>
