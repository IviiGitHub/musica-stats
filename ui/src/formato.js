export const numero = (n) => n.toLocaleString('es-AR')
export const compacto = (n) => (n < 1000 ? String(n) : `${Math.round(n / 1000)}k`)
