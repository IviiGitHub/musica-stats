<script setup>
import { invoke } from '@tauri-apps/api/core'
import { computed, ref, watch } from 'vue'
import { numero } from './formato'
import Rankings from './Rankings.vue'

const props = defineProps({
  // Fecha de la última reproducción guardada, en milisegundos.
  ultima: { type: Number, default: null },
})

// El selector de fecha trabaja con texto 'AAAA-MM-DD', en la hora del teléfono.
const aTexto = (d) =>
  [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-')

function limites(texto, corrimiento = 0) {
  const [anio, mes, dia] = texto.split('-').map(Number)
  return [new Date(anio, mes - 1, dia + corrimiento), new Date(anio, mes - 1, dia + corrimiento + 1)]
}

const fecha = ref(aTexto(new Date(props.ultima ?? Date.now())))
const vista = ref('escuchas')
const resumen = ref(null)
const escuchas = ref([])
const error = ref('')

const titulo = computed(() =>
  limites(fecha.value)[0].toLocaleDateString('es-AR', {
    weekday: 'long',
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  }),
)
const hora = (ms) =>
  new Date(ms).toLocaleTimeString('es-AR', { hour: '2-digit', minute: '2-digit', hour12: false })

function correr(dias) {
  fecha.value = aTexto(limites(fecha.value, dias)[0])
}

watch(
  fecha,
  async (pedida) => {
    if (!pedida) return
    const [desde, hasta] = limites(pedida).map((d) => d.getTime())
    error.value = ''
    try {
      const [r, lista] = await Promise.all([
        invoke('resumen', { desde, hasta, salteadas: false, puestos: 10 }),
        invoke('escuchas', { desde, hasta }),
      ])
      // Si mientras tanto se eligió otro día, esta respuesta ya no sirve.
      if (pedida !== fecha.value) return
      resumen.value = r
      escuchas.value = lista
    } catch (e) {
      error.value = String(e)
    }
  },
  { immediate: true },
)
</script>

<template>
  <h1>Calendario</h1>
  <div class="selector">
    <button aria-label="Día anterior" @click="correr(-1)">‹</button>
    <input v-model="fecha" type="date" aria-label="Día" required />
    <button aria-label="Día siguiente" @click="correr(1)">›</button>
  </div>
  <p v-if="error" role="alert">{{ error }}</p>

  <template v-if="resumen && fecha">
    <p class="suave titulo">{{ titulo }}</p>
    <div v-if="!resumen.total" class="vacio">
      <h2>No escuchaste nada este día</h2>
    </div>
    <template v-else>
      <p class="titulo">
        <strong>{{ numero(resumen.minutos_totales) }}</strong> minutos ·
        <strong>{{ numero(resumen.reproducciones) }}</strong> reproducciones
      </p>
      <div class="vistas">
        <button :aria-pressed="vista === 'escuchas'" @click="vista = 'escuchas'">Lo que sonó</button>
        <button :aria-pressed="vista === 'rankings'" @click="vista = 'rankings'">Rankings</button>
      </div>
      <div v-if="vista === 'escuchas'" class="tarjeta">
        <ol>
          <li v-for="(e, i) in escuchas" :key="i">
            <span class="suave">{{ hora(e.fecha) }}</span>
            <div>
              <p>{{ e.cancion }}</p>
              <p class="suave">{{ e.artista }}</p>
            </div>
          </li>
        </ol>
      </div>
      <Rankings v-else :resumen="resumen" periodo="dia" sin-titulo />
    </template>
  </template>
</template>

<style scoped>
.selector,
.vistas {
  display: flex;
  gap: 0.5rem;
  margin: 0.75rem 0;
}
.selector input {
  flex: 1;
  min-width: 0;
  font: inherit;
  color: var(--texto);
  background: var(--superficie);
  border: 1px solid var(--borde);
  border-radius: 12px;
  padding: 0.5rem 0.75rem;
}
.vistas button {
  flex: 1;
}
.vistas button[aria-pressed='true'] {
  background: var(--acento-fondo);
}
.titulo::first-letter {
  text-transform: uppercase;
}
ol {
  list-style: none;
  margin: 0;
  padding: 0;
}
li {
  display: flex;
  gap: 0.75rem;
  padding: 0.6rem 0;
  font-variant-numeric: tabular-nums;
}
li + li {
  border-top: 1px solid var(--borde);
}
li div {
  min-width: 0;
}
li p {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
</style>
