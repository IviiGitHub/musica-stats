<script setup>
import { computed } from 'vue'
import { compacto, numero } from './formato'
import GraficoPeriodo from './GraficoPeriodo.vue'
import Ultimas from './Ultimas.vue'

const props = defineProps({
  resumen: { type: Object, required: true },
  historial: { type: Object, required: true },
  periodo: { type: String, required: true },
  desde: { type: Number, default: null },
  ocupado: Boolean,
})
defineEmits(['importar'])

const maximo = computed(() => Math.max(1, ...(props.resumen.por_anio ?? []).map((a) => a.valor)))
const rango = computed(() => {
  const anios = props.historial.anios
  return anios.length ? `${anios.at(-1)}-${anios[0]}` : ''
})
</script>

<template>
  <div v-if="!historial.total" class="vacio">
    <h2>Todavía no hay datos</h2>
    <p class="suave">Importá tu historial de escucha para ver tus estadísticas.</p>
    <button class="principal" :disabled="ocupado" @click="$emit('importar')">
      Importar historial
    </button>
  </div>
  <template v-else>
    <h1>Tu escucha</h1>
    <div v-if="!resumen.total" class="vacio">
      <h2>No escuchaste nada en este período</h2>
      <p class="suave">Si escuchaste música, importá un historial más nuevo desde Ajustes.</p>
    </div>
    <Ultimas v-if="!resumen.total" :historial="historial" />
    <template v-else>
    <div class="tarjeta destacada">
      <p class="suave">{{
          {
            semana: 'Desde el lunes',
            mes: 'Último mes',
            trimestre: 'Últimos 3 meses',
            todo: `Historial completo · ${rango}`,
          }[periodo]
        }}</p>
      <div class="totales">
        <div>
          <p class="numero">{{ numero(resumen.minutos_totales) }}</p>
          <p class="suave">minutos escuchados</p>
        </div>
        <div>
          <p class="numero">{{ numero(resumen.reproducciones) }}</p>
          <p class="suave">reproducciones</p>
        </div>
      </div>
    </div>

    <GraficoPeriodo
      v-if="periodo !== 'todo' && desde && resumen.por_dia"
      :por-dia="resumen.por_dia"
      :desde="desde"
      :periodo="periodo"
    />

    <Ultimas :historial="historial" />

    <h2>Tus número uno</h2>
    <div v-if="resumen.artistas.length" class="tarjeta uno">
      <p class="suave">Artista</p>
      <strong>{{ resumen.artistas[0].nombre }}</strong>
      <p class="suave">{{ numero(resumen.artistas[0].valor) }} reproducciones</p>
    </div>
    <div v-if="resumen.canciones.length" class="tarjeta uno">
      <p class="suave">Canción</p>
      <strong>{{ resumen.canciones[0].nombre }}</strong>
      <p class="suave">
        {{ resumen.canciones[0].detalle }} · {{ numero(resumen.canciones[0].valor) }} veces
      </p>
    </div>

    <template v-if="periodo === 'todo' && resumen.por_anio">
      <h2>Minutos por año</h2>
      <div class="tarjeta grafico">
        <div v-for="a in resumen.por_anio" :key="a.anio">
          <small>{{ compacto(a.valor) }}</small>
          <span :style="{ height: `${(a.valor / maximo) * 6}rem` }"></span>
          <small>{{ a.anio }}</small>
        </div>
      </div>
    </template>
    </template>
  </template>
</template>

<style scoped>
.totales {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem 2rem;
  margin-top: 0.5rem;
}
.uno {
  margin-bottom: 0.6rem;
}
.grafico {
  display: flex;
  align-items: flex-end;
  gap: 0.5rem;
  overflow-x: auto;
}
.grafico div {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.3rem;
  color: var(--texto-suave);
}
.grafico span {
  width: 100%;
  background: var(--acento);
  border-radius: 6px 6px 0 0;
}
</style>
