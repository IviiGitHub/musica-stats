<template>
  <div class="soles" aria-hidden="true">
    <svg v-for="n in 3" :key="n" viewBox="-50 -50 100 100">
      <g fill="currentColor">
        <circle r="17" />
        <template v-for="i in 16" :key="i">
          <path d="M-3 -19 L0 -49 L3 -19 Z" :transform="`rotate(${i * 22.5})`" />
          <path
            d="M-3 -19 C-7 -27 2 -31 0 -41 C7 -32 -1 -27 3 -19 Z"
            :transform="`rotate(${i * 22.5 + 11.25})`"
          />
        </template>
      </g>
    </svg>
  </div>
</template>

<style scoped>
.soles {
  position: fixed;
  inset: 0;
  overflow: hidden;
  pointer-events: none;
  z-index: -1;
  color: var(--sol);
  opacity: 0.14;
}
svg {
  position: absolute;
  animation:
    girar 60s linear infinite,
    flotar 23s ease-in-out infinite alternate;
}
svg:nth-child(1) {
  width: 18rem;
  top: -4rem;
  right: -6rem;
}
svg:nth-child(2) {
  width: 9rem;
  top: 55%;
  left: -2rem;
  animation-delay: -20s;
}
svg:nth-child(3) {
  width: 13rem;
  bottom: -2rem;
  right: 5%;
  animation-delay: -41s;
}
@keyframes girar {
  to {
    rotate: 360deg;
  }
}
@keyframes flotar {
  to {
    translate: 2rem 3rem;
  }
}
@media (prefers-reduced-motion: reduce) {
  svg {
    animation: none;
  }
}
</style>
