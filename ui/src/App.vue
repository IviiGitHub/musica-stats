<script setup>
import { invoke } from '@tauri-apps/api/core'
import { onMounted, ref } from 'vue'
import Ranking from './Ranking.vue'

const resumen = ref(null)
const anio = ref(null)
const plataforma = ref(null)
const salteadas = ref(false)
const puestos = ref(10)
const ocupado = ref(false)
const error = ref('')
const aviso = ref('')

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
  }
}

async function cargar() {
  resumen.value = await invoke('resumen', {
    anio: anio.value,
    plataforma: plataforma.value,
    salteadas: salteadas.value,
    puestos: puestos.value,
  })
}

const actualizar = () => conEspera(cargar)
const importar = () =>
  conEspera(async () => {
    try {
      const archivos = await invoke('importar')
      if (archivos) aviso.value = `Archivos importados: ${archivos}`
    } finally {
      // si falla a la mitad, lo ya guardado se muestra igual
      await cargar()
    }
  })

onMounted(actualizar)
</script>

<template>
  <main>
    <header>
      <h1>Música Stats</h1>
      <div class="controles">
        <select v-model="anio" :disabled="ocupado" @change="actualizar">
          <option :value="null">Todos los años</option>
          <option v-for="a in resumen?.anios" :key="a" :value="a">{{ a }}</option>
        </select>
        <select v-model="plataforma" :disabled="ocupado" @change="actualizar">
          <option :value="null">Todos los dispositivos</option>
          <option value="celular">Celular</option>
          <option value="computadora">Computadora</option>
          <option value="otra">Otros</option>
        </select>
        <select v-model="puestos" :disabled="ocupado" @change="actualizar">
          <option v-for="n in [5, 10, 25, 50, 100]" :key="n" :value="n">Top {{ n }}</option>
        </select>
        <label>
          <input v-model="salteadas" type="checkbox" :disabled="ocupado" @change="actualizar" />
          Solo salteadas
        </label>
        <button :disabled="ocupado" @click="importar">Importar</button>
      </div>
    </header>

    <p v-if="error" class="error">{{ error }}</p>
    <p v-if="aviso">{{ aviso }}</p>
    <p v-if="ocupado">Cargando…</p>

    <template v-if="resumen">
      <p class="total">{{ resumen.total.toLocaleString('es-AR') }} reproducciones ·
        {{ resumen.minutos_totales.toLocaleString('es-AR') }} minutos</p>
      <p v-if="!resumen.total">
        {{
          resumen.anios.length
            ? 'Nada coincide con esos filtros.'
            : 'No hay datos. Tocá Importar y elegí los JSON de tu historial.'
        }}
      </p>
      <div v-else class="rankings">
        <Ranking titulo="Artistas más escuchados" unidad="veces" :puestos="resumen.artistas" />
        <Ranking titulo="Artistas por tiempo" unidad="min" :puestos="resumen.minutos" />
        <Ranking titulo="Canciones" unidad="veces" :puestos="resumen.canciones" />
      </div>
    </template>
  </main>
</template>

<style>
:root {
  color-scheme: light dark;
  font-family: system-ui, sans-serif;
}
body {
  margin: 0;
  padding: 1.25rem;
}
main {
  max-width: 60rem;
  margin: 0 auto;
}
header {
  display: flex;
  flex-wrap: wrap;
  gap: 1rem;
  align-items: center;
  justify-content: space-between;
}
.controles {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}
select,
button {
  font: inherit;
  padding: 0.4rem 0.8rem;
}
.total {
  opacity: 0.7;
}
.error {
  color: #d33;
}
.rankings {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
  gap: 1.5rem;
}
</style>
