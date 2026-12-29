<script setup>
import { reactive } from 'vue'

const props = defineProps({
  filtros: { type: Object, required: true },
  anios: { type: Array, required: true },
  conAnio: Boolean,
})
const emit = defineEmits(['aplicar', 'cerrar'])

const borrador = reactive({ ...props.filtros })
const dispositivos = [
  [null, 'Todos'],
  ['celular', 'Celular'],
  ['computadora', 'Computadora'],
  ['otra', 'Otros'],
]

function limpiar() {
  Object.assign(borrador, { anio: null, plataforma: null, salteadas: false, puestos: 10 })
}
</script>

<template>
  <div class="fondo" @click.self="emit('cerrar')">
    <div class="hoja" role="dialog" aria-label="Filtros">
      <div class="titulo">
        <h2>Filtros</h2>
        <button aria-label="Cerrar" @click="emit('cerrar')">✕</button>
      </div>

      <h2 v-if="conAnio">Año</h2>
      <select v-if="conAnio" v-model="borrador.anio" class="ancho" aria-label="Año">
        <option :value="null">Todos los años</option>
        <option v-for="a in anios" :key="a" :value="a">{{ a }}</option>
      </select>

      <h2>Dispositivo</h2>
      <div class="opciones">
        <button
          v-for="[valor, nombre] in dispositivos"
          :key="nombre"
          :aria-pressed="borrador.plataforma === valor"
          @click="borrador.plataforma = valor"
        >
          {{ nombre }}
        </button>
      </div>

      <label class="salteadas">
        Solo salteadas
        <input v-model="borrador.salteadas" type="checkbox" />
      </label>

      <h2>Cantidad de puestos</h2>
      <div class="opciones">
        <button
          v-for="n in [5, 10, 25, 50, 100]"
          :key="n"
          :aria-pressed="borrador.puestos === n"
          @click="borrador.puestos = n"
        >
          {{ n }}
        </button>
      </div>

      <div class="acciones">
        <button @click="limpiar">Limpiar</button>
        <button class="principal" @click="emit('aplicar', { ...borrador })">Aplicar</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.fondo {
  position: fixed;
  inset: 0;
  display: flex;
  align-items: flex-end;
  background: #0009;
  z-index: 2;
}
.hoja {
  width: 100%;
  max-width: 30rem;
  max-height: 90vh;
  overflow-y: auto;
  margin: 0 auto;
  background: var(--superficie);
  border-radius: 24px 24px 0 0;
  padding: 0.75rem 1.25rem calc(1.25rem + env(safe-area-inset-bottom));
}
.titulo,
.salteadas,
.acciones {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}
.opciones {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.opciones button {
  flex: 1;
}
.salteadas {
  margin-top: 1.25rem;
  font-weight: 600;
}
.salteadas input {
  width: 1.4rem;
  height: 1.4rem;
  accent-color: var(--acento);
}
.acciones {
  margin-top: 1.5rem;
}
.acciones button {
  flex: 1;
}
</style>
