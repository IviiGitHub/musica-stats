<script setup>
import { ref } from 'vue'
import { numero } from './formato'
import { usuario } from './listenbrainz'
import { TEMAS, tema } from './temas'

defineProps({
  registros: { type: Number, required: true },
  progreso: { type: Object, default: null },
  ocupado: Boolean,
})
defineEmits(['importar', 'conectar', 'sincronizar'])

const escrito = ref('')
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

  <h2>ListenBrainz</h2>
  <div class="tarjeta">
    <template v-if="usuario">
      <p class="suave">Conectado como</p>
      <strong>{{ usuario }}</strong>
      <button class="principal ancho" :disabled="ocupado" @click="$emit('sincronizar')">
        Sincronizar ahora
      </button>
      <button class="ancho" :disabled="ocupado" @click="$emit('conectar', '')">Desconectar</button>
    </template>
    <form v-else @submit.prevent="escrito.trim() && $emit('conectar', escrito.trim())">
      <p class="suave">Con tu nombre de usuario, la app trae lo que vas escuchando.</p>
      <input
        v-model="escrito"
        class="ancho"
        placeholder="Usuario de ListenBrainz"
        aria-label="Usuario de ListenBrainz"
        autocapitalize="off"
        autocomplete="off"
        spellcheck="false"
      />
      <button class="principal ancho" :disabled="ocupado || !escrito.trim()">Conectar</button>
    </form>
  </div>

  <h2>Tema</h2>
  <select v-model="tema" class="ancho" aria-label="Tema">
    <option v-for="[id, nombre] in TEMAS" :key="id" :value="id">{{ nombre }}</option>
  </select>

  <div class="tarjeta destacada privacidad">
    <strong>Tu historial es tuyo</strong>
    <p class="suave">Tus datos se guardan en este teléfono. Si conectás ListenBrainz, se le envía tu nombre de
      usuario para descargar tus escuchas, que allí son públicas.</p>
  </div>
</template>

<style scoped>
input {
  box-sizing: border-box;
  margin-top: 0.75rem;
  font: inherit;
  color: var(--texto);
  background: var(--fondo);
  border: 1px solid var(--borde);
  border-radius: 12px;
  padding: 0.6rem 0.75rem;
}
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
