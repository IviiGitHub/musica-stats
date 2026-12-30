<script setup>
import { invoke } from '@tauri-apps/api/core'
import { ref, watch } from 'vue'

const props = defineProps({
  // Cambia cada vez que se vuelven a cargar los datos (importación o sincronización).
  historial: { type: Object, required: true },
})

const MAXIMO = 100
const limitar = (n) => Math.min(MAXIMO, Math.max(1, Math.round(Number(n)) || 5))

const cantidad = ref(limitar(localStorage.getItem('ultimasCantidad')))
const escuchas = ref([])
const error = ref('')

function cambiar(evento) {
  cantidad.value = limitar(evento.target.value)
  // El campo muestra el valor ya ajustado, aunque se haya escrito otra cosa.
  evento.target.value = cantidad.value
  localStorage.setItem('ultimasCantidad', cantidad.value)
}

watch(
  [() => props.historial, cantidad],
  async () => {
    const n = cantidad.value
    try {
      const lista = await invoke('ultimas_escuchas', { n })
      if (n === cantidad.value) escuchas.value = lista
      error.value = ''
    } catch (e) {
      error.value = String(e)
    }
  },
  { immediate: true },
)

function cuando(ms) {
  const minutos = Math.floor((Date.now() - ms) / 60_000)
  if (minutos < 1) return 'recién'
  if (minutos < 60) return `hace ${minutos} min`
  if (minutos < 24 * 60) return `hace ${Math.floor(minutos / 60)} h`
  return new Date(ms).toLocaleDateString('es-AR', { day: 'numeric', month: 'short' })
}
</script>

<template>
  <div class="titulo">
    <h2>Últimas escuchas</h2>
    <label class="suave">
      Ver
      <input type="number" inputmode="numeric" min="1" :max="MAXIMO" :value="cantidad" @change="cambiar" />
    </label>
  </div>
  <p v-if="error" role="alert">{{ error }}</p>
  <div v-if="escuchas.length" class="tarjeta">
    <ol>
      <li v-for="(e, i) in escuchas" :key="i">
        <div>
          <p>{{ e.cancion }}</p>
          <p class="suave">{{ e.artista }}</p>
        </div>
        <span class="suave">{{ cuando(e.fecha) }}</span>
      </li>
    </ol>
  </div>
</template>

<style scoped>
.titulo {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
input {
  width: 4.5rem;
  margin-left: 0.4rem;
  font: inherit;
  color: var(--texto);
  background: var(--superficie);
  border: 1px solid var(--borde);
  border-radius: 10px;
  padding: 0.3rem 0.5rem;
}
ol {
  list-style: none;
  margin: 0;
  padding: 0;
}
li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.55rem 0;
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
li span {
  white-space: nowrap;
}
</style>
