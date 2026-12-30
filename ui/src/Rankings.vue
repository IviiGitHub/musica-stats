<script setup>
import { computed, ref, watch } from 'vue'
import { numero } from './formato'

const props = defineProps({
  resumen: { type: Object, required: true },
  filtrosActivos: { type: Number, default: 0 },
  // Dentro del calendario no lleva título ni botón de filtros.
  sinTitulo: Boolean,
  periodo: { type: String, required: true },
})
defineEmits(['filtros', 'limpiar'])

const tab = ref('artistas')
const orden = ref('cantidad')

const tabs = computed(() =>
  [
    { id: 'artistas', nombre: 'Artistas', columna: 'Artista', cantidad: 'artistas', tiempo: 'minutos' },
    { id: 'canciones', nombre: 'Canciones', columna: 'Canción', cantidad: 'canciones', tiempo: 'canciones_tiempo' },
    { id: 'albumes', nombre: 'Álbumes', columna: 'Álbum', cantidad: 'albumes', tiempo: 'albumes_tiempo' },
  ].filter((t) => props.resumen[t.cantidad]),
)
const actual = computed(() => tabs.value.find((t) => t.id === tab.value))
const hayTiempo = computed(() => Boolean(props.resumen[actual.value.tiempo]))
watch(hayTiempo, (hay) => {
  if (!hay) orden.value = 'cantidad'
})
const puestos = computed(() => props.resumen[actual.value[orden.value]] ?? [])
</script>

<template>
  <h1 v-if="!sinTitulo">Rankings</h1>

  <div class="tabs">
    <button v-for="t in tabs" :key="t.id" :aria-pressed="tab === t.id" @click="tab = t.id">
      {{ t.nombre }}
    </button>
  </div>

  <div class="barra">
    <template v-if="hayTiempo">
      <button :aria-pressed="orden === 'cantidad'" @click="orden = 'cantidad'">Cantidad</button>
      <button :aria-pressed="orden === 'tiempo'" @click="orden = 'tiempo'">Tiempo</button>
    </template>
    <button v-if="!sinTitulo" class="filtros" :aria-pressed="filtrosActivos > 0" @click="$emit('filtros')">
      Filtros{{ filtrosActivos ? ` · ${filtrosActivos}` : '' }}
    </button>
  </div>

  <div v-if="!puestos.length" class="vacio">
    <h2>No hay resultados</h2>
    <p class="suave">
      {{ periodo === 'todo' ? 'Probá con otro año o dispositivo, o quitá filtros.' : 'No hay escuchas en este período.' }}
    </p>
    <button v-if="filtrosActivos" class="principal" @click="$emit('limpiar')">Limpiar filtros</button>
  </div>
  <div v-else class="tarjeta">
    <div class="fila encabezado">
      <span class="puesto">#</span>
      <span class="nombre">{{ actual.columna }}</span>
      <span>{{ orden === 'tiempo' ? 'Minutos' : tab === 'albumes' ? 'Temas sonados' : 'Reproducciones' }}</span>
    </div>
    <ol>
      <li v-for="(p, i) in puestos" :key="`${p.nombre}|${p.detalle}`" class="fila">
        <span class="puesto">{{ String(i + 1).padStart(2, '0') }}</span>
        <div class="nombre">
          <p>{{ p.nombre }}</p>
          <p v-if="p.detalle" class="suave">{{ p.detalle }}</p>
        </div>
        <strong>{{ numero(p.valor) }}</strong>
      </li>
    </ol>
  </div>
</template>

<style scoped>
.tabs {
  display: flex;
  gap: 0.25rem;
  background: var(--superficie);
  border: 1px solid var(--borde);
  border-radius: 14px;
  padding: 0.25rem;
}
.tabs button {
  flex: 1;
  border-color: transparent;
  border-radius: 10px;
}
.barra {
  display: flex;
  gap: 0.5rem;
  margin: 0.75rem 0;
}
.filtros {
  margin-left: auto;
}
ol {
  list-style: none;
  margin: 0;
  padding: 0;
}
.fila {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.75rem 0;
  font-variant-numeric: tabular-nums;
}
li + li {
  border-top: 1px solid var(--borde);
}
.encabezado {
  padding-top: 0;
  border-bottom: 1px solid var(--borde);
  color: var(--texto-suave);
  font-size: 0.7rem;
  font-weight: 600;
  text-transform: uppercase;
}
.puesto {
  min-width: 1.75rem;
  text-align: center;
  color: var(--texto-suave);
  font-size: 0.8rem;
}
.nombre {
  flex: 1;
  min-width: 0;
}
.nombre p {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
li:first-child {
  color: var(--acento);
  font-weight: 600;
}
li:first-child .puesto {
  background: var(--acento-fondo);
  color: var(--acento);
  border-radius: 8px;
  padding: 0.3rem 0;
}
</style>
