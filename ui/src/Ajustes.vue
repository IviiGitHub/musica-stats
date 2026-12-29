<script setup>
import { numero } from './formato'
import { TEMAS, tema } from './temas'

defineProps({
  registros: { type: Number, required: true },
  progreso: { type: Object, default: null },
  ocupado: Boolean,
})
defineEmits(['importar'])
</script>

<template>
  <h1>Ajustes</h1>

  <div v-if="progreso" class="tarjeta">
    <strong>Importando historial</strong>
    <progress :value="progreso.hechos" :max="progreso.total"></progress>
    <p class="suave">{{ progreso.hechos }} de {{ progreso.total }} archivos</p>
  </div>
  <div v-else class="tarjeta">
    <p class="suave">Guardado en este teléfono</p>
    <p class="numero">{{ numero(registros) }}</p>
    <p class="suave">registros guardados</p>
    <button class="principal ancho" :disabled="ocupado" @click="$emit('importar')">
      Importar historial
    </button>
  </div>

  <h2>Tema</h2>
  <select v-model="tema" class="ancho" aria-label="Tema">
    <option v-for="[id, nombre] in TEMAS" :key="id" :value="id">{{ nombre }}</option>
  </select>

  <div class="tarjeta destacada privacidad">
    <strong>Tu historial es tuyo</strong>
    <p class="suave">Los datos se guardan solo en este teléfono. No se envían a ningún servidor.</p>
  </div>
</template>

<style scoped>
.tarjeta button {
  margin-top: 0.75rem;
}
progress {
  width: 100%;
  margin: 0.75rem 0 0.25rem;
  accent-color: var(--acento);
}
.privacidad {
  margin-top: 0.75rem;
}
</style>
