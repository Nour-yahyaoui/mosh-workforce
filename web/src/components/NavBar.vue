<script setup>
import { ref, onMounted, onUnmounted } from 'vue'

const scrolled = ref(false)
const open = ref(false)
const links = [
  { href: '#idea', label: 'Idea' },
  { href: '#architecture', label: 'Architecture' },
  { href: '#workforce', label: 'Workforce' },
  { href: '#founder', label: 'Founder' }
]

const onScroll = () => (scrolled.value = window.scrollY > 12)
onMounted(() => window.addEventListener('scroll', onScroll, { passive: true }))
onUnmounted(() => window.removeEventListener('scroll', onScroll))
</script>

<template>
  <header class="nav" :class="{ scrolled }">
    <div class="container nav-inner">
      <a href="#top" class="brand">
        <span class="logo" aria-hidden="true"></span>
        Pompei
      </a>
      <nav class="links" :class="{ open }">
        <a v-for="l in links" :key="l.href" :href="l.href" @click="open = false">{{ l.label }}</a>
        <a href="https://github.com/Nour-yahyaoui/pompei-workforce" target="_blank" rel="noopener" class="gh">GitHub</a>
      </nav>
      <button class="btn btn-primary cta" @click="open = !open">Menu</button>
    </div>
  </header>
</template>

<style scoped>
.nav {
  position: sticky;
  top: 0;
  z-index: 50;
  transition: background 0.3s ease, border-color 0.3s ease, backdrop-filter 0.3s ease;
  border-bottom: 1px solid transparent;
}
.nav.scrolled {
  background: rgba(7, 10, 18, 0.72);
  backdrop-filter: blur(14px);
  -webkit-backdrop-filter: blur(14px);
  border-bottom-color: var(--border);
}
.nav-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 68px;
}
.brand {
  font-weight: 800;
  font-size: 1.2rem;
  letter-spacing: -0.02em;
  display: flex;
  align-items: center;
  gap: 10px;
}
.logo {
  width: 26px;
  height: 26px;
  border-radius: 8px;
  background: var(--grad);
  box-shadow: 0 0 24px -4px rgba(52, 227, 208, 0.7);
  animation: spin 9s linear infinite;
}
@keyframes spin { to { transform: rotate(360deg); } }
.links {
  display: flex;
  align-items: center;
  gap: 26px;
}
.links a {
  color: var(--muted);
  font-size: 0.95rem;
  font-weight: 500;
  transition: color 0.2s ease;
}
.links a:hover { color: var(--text); }
.links a.gh {
  border: 1px solid var(--border-strong);
  padding: 7px 14px;
  border-radius: 999px;
  color: var(--text);
}
.cta { display: none; }
@media (max-width: 860px) {
  .links {
    position: absolute;
    top: 68px;
    left: 0;
    right: 0;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: 16px 24px 22px;
    background: rgba(7, 10, 18, 0.96);
    border-bottom: 1px solid var(--border);
    transform: translateY(-12px);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.25s ease, transform 0.25s ease;
  }
  .links.open { transform: none; opacity: 1; pointer-events: auto; }
  .links a { width: 100%; padding: 10px 0; }
  .cta { display: inline-flex; }
}
</style>
