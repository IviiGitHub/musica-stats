import { ref, watchEffect } from 'vue'

export const TEMAS = [
  ['rusty', 'Rusty'],
  ['vitrum-claro', 'Vitrum Lux'],
  ['vitrum-oscuro', 'Vitrum Nox'],
  ['caelum', 'Caelum'],
  ['argentium', 'Argentium'],
  ['argentium-dark', 'Argentium Dark'],
  ['original', 'Lila'],
  ['mocha', 'Catppuccin Mocha'],
  ['latte', 'Catppuccin Latte'],
  ['gruvbox', 'Gruvbox'],
  ['nord', 'Nord'],
  ['verde-oscuro', 'Viridis Nox'],
  ['verde-claro', 'Viridis Lux'],
  ['manzana-oscuro', 'Roseus Nox'],
  ['manzana-claro', 'Roseus Lux'],
  ['rojo-oscuro', 'Ruber Nox'],
  ['rojo-claro', 'Ruber Lux'],
  ['violeta-oscuro', 'Violaceus Nox'],
  ['violeta-claro', 'Violaceus Lux'],
  ['marea-oscuro', 'Caeruleus Nox'],
  ['marea-claro', 'Caeruleus Lux'],
  ['naranja-oscuro', 'Aurantius Nox'],
  ['naranja-claro', 'Aurantius Lux'],
]

export const tema = ref(localStorage.getItem('tema') ?? 'original')

watchEffect(() => {
  document.documentElement.dataset.tema = tema.value
  localStorage.setItem('tema', tema.value)
})
