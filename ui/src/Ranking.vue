<script setup>
defineProps({
  titulo: { type: String, required: true },
  unidad: { type: String, required: true },
  puestos: { type: Array, required: true },
})
</script>

<template>
  <section>
    <h2>{{ titulo }}</h2>
    <ol>
      <li v-for="p in puestos" :key="p.nombre + p.detalle">
        <div>
          <strong>{{ p.nombre }}</strong>
          <small v-if="p.detalle">{{ p.detalle }}</small>
        </div>
        <span>{{ p.valor.toLocaleString('es-AR') }} {{ unidad }}</span>
      </li>
    </ol>
  </section>
</template>

<style scoped>
h2 {
  font-size: 1.05rem;
}
ol {
  padding-left: 1.5rem;
}
li {
  margin-bottom: 0.5rem;
}
div {
  display: flex;
  flex-direction: column;
}
small,
span {
  opacity: 0.7;
}
span {
  font-size: 0.85rem;
}
</style>
