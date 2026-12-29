import { invoke } from '@tauri-apps/api/core'
import { ref, watchEffect } from 'vue'

export const usuario = ref(localStorage.getItem('usuarioLB') ?? '')

watchEffect(() => localStorage.setItem('usuarioLB', usuario.value))

// Al cambiar de usuario hay que empezar de cero.
export function olvidar() {
  localStorage.removeItem('ultimaLB')
}

export async function sincronizarAhora() {
  const desde = Number(localStorage.getItem('ultimaLB')) || null
  const { nuevas, ultima } = await invoke('sincronizar', { usuario: usuario.value, desde })
  if (ultima) localStorage.setItem('ultimaLB', ultima)
  return nuevas
}
