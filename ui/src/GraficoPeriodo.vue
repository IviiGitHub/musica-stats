<script setup>
import { computed } from 'vue'
import { compacto, numero } from './formato'

const props = defineProps({
  // [{ dia: 'AAAA-MM-DD', valor: minutos }], solo los días con música.
  porDia: { type: Array, required: true },
  desde: { type: Number, required: true },
  periodo: { type: String, required: true },
})

const aTexto = (d) =>
  [d.getFullYear(), d.getMonth() + 1, d.getDate()].map((n) => String(n).padStart(2, '0')).join('-')
const lunesDe = (d) =>
  new Date(d.getFullYear(), d.getMonth(), d.getDate() - ((d.getDay() + 6) % 7))

// Una barra por día; en el trimestre, una por semana. Los huecos quedan en cero.
const barras = computed(() => {
  const porSemana = props.periodo === 'trimestre'
  const minutos = new Map(props.porDia.map((d) => [d.dia, d.valor]))
  const dia = new Date(props.desde)
  const fin = new Date()
  // La semana se muestra entera, de lunes a domingo.
  if (props.periodo === 'semana') fin.setTime(new Date(dia).setDate(dia.getDate() + 6))

  const lista = []
  let anterior
  for (; dia <= fin; dia.setDate(dia.getDate() + 1)) {
    const clave = aTexto(porSemana ? lunesDe(dia) : dia)
    if (clave !== anterior) {
      lista.push({ clave, fecha: new Date(dia), valor: 0 })
      anterior = clave
    }
    lista.at(-1).valor += minutos.get(aTexto(dia)) ?? 0
  }
  return lista.map((b, i) => ({ ...b, etiqueta: etiqueta(b, i, lista) }))
})

function etiqueta({ fecha }, i, lista) {
  if (props.periodo === 'semana') return 'LMMJVSD'[(fecha.getDay() + 6) % 7]
  if (props.periodo === 'mes') return (lista.length - 1 - i) % 7 === 0 ? fecha.getDate() : ''
  // La primera barra no se rotula si el mes cambia enseguida: se pisarían los nombres.
  const nuevoMes =
    i === 0
      ? lista[2]?.fecha.getMonth() === fecha.getMonth()
      : fecha.getMonth() !== lista[i - 1].fecha.getMonth()
  return nuevoMes ? fecha.toLocaleDateString('es-AR', { month: 'short' }) : ''
}

const maximo = computed(() => Math.max(1, ...barras.value.map((b) => b.valor)))
</script>

<template>
  <h2>{{ periodo === 'trimestre' ? 'Minutos por semana' : 'Minutos por día' }}</h2>
  <div class="tarjeta">
    <p v-if="periodo !== 'semana'" class="suave">Máximo: {{ numero(maximo) }} minutos</p>
    <div class="grafico" :class="{ apretado: periodo === 'mes' }">
      <div v-for="b in barras" :key="b.clave" :title="`${b.clave}: ${numero(b.valor)} minutos`">
        <small v-if="periodo === 'semana'">{{ b.valor ? compacto(b.valor) : '' }}</small>
        <span :style="{ height: `${(b.valor / maximo) * 6}rem` }"></span>
        <small class="etiqueta">{{ b.etiqueta }}</small>
      </div>
    </div>
  </div>
</template>

<style scoped>
.grafico {
  display: flex;
  align-items: flex-end;
  gap: 0.35rem;
  margin-top: 0.5rem;
}
.apretado {
  gap: 2px;
}
.grafico div {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.3rem;
  color: var(--texto-suave);
}
.grafico span {
  width: 100%;
  background: var(--acento);
  border-radius: 4px 4px 0 0;
}
.etiqueta {
  height: 1.2em;
  white-space: nowrap;
}
</style>
