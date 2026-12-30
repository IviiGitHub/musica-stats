import { invoke } from '@tauri-apps/api/core'
import { ref } from 'vue'

// La cuenta verificada la guarda la parte de Rust; acá solo se muestra.
export const usuario = ref('')

export async function leerCuenta() {
  usuario.value = (await invoke('cuenta')) ?? ''
}

export async function terminarSesion(enlace) {
  const nombre = await invoke('terminar_sesion', { enlace })
  if (nombre) {
    localStorage.removeItem('ultimaLB')
    usuario.value = nombre
  }
  return nombre
}

export async function cerrarSesion() {
  await invoke('cerrar_sesion')
  localStorage.removeItem('ultimaLB')
  usuario.value = ''
}

const CADA_CUANTO = 10 * 60 * 1000

export const tocaSincronizar = () =>
  Date.now() - Number(localStorage.getItem('intentoLB')) > CADA_CUANTO

export async function sincronizarAhora() {
  localStorage.setItem('intentoLB', Date.now())
  const desde = Number(localStorage.getItem('ultimaLB')) || null
  const { nuevas, ultima } = await invoke('sincronizar', { desde })
  if (ultima) localStorage.setItem('ultimaLB', ultima)
  return nuevas
}
