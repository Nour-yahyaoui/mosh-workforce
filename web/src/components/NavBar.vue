<script setup>
import { ref, onMounted, onUnmounted } from 'vue'

const scrolled = ref(false)
const open = ref(false)
const links = [
  { href: '#idea', label: '01 / Idea' },
  { href: '#architecture', label: '02 / Architecture' },
  { href: '#workforce', label: '03 / Workforce' },
  { href: '#founder', label: '04 / Founder' }
]

const onScroll = () => (scrolled.value = window.scrollY > 12)
onMounted(() => window.addEventListener('scroll', onScroll, { passive: true }))
onUnmounted(() => window.removeEventListener('scroll', onScroll))
</script>

<template>
  <header class="nav" :class="{ scrolled }">
    <div class="container nav-inner">
      <a href="#top" class="brand">
        <span class="mark" aria-hidden="true"></span>
        <span class="brand-text">POMPEI<span class="sub">.os</span></span>
      </a>
      <nav class="links" :class="{ open }">
        <a v-for="l in links" :key="l.href" :href="l.href" @click="open = false">{{ l.label }}</a>
        <a href="https://github.com/Nour-yahyaoui/pompei-workforce" target="_blank" rel="noopener" class="gh">REPO ↗</a>
      </nav>
      <button class="btn btn-primary cta" @click="open = !open">MENU</button>
    </div>
  </header>
</template>

<style scoped>
.nav {
  position: sticky;
  top: 0;
  z-index: 50;
  transition: background 0.3s ease, border-color 0.3s ease;
  border-bottom: 1px solid var(--border);
}
.nav.scrolled {
  background: rgba(10, 22, 40, 0.85);
  backdrop-filter: blur(10px);
  -webkit-backdrop-filter: blur(10px);
  border-bottom-color: var(--border-strong);
}
.nav-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 64px;
}
.brand {
  display: flex;
  align-items: center;
  gap: 12px;
}
.mark {
  width: 22px;
  height: 22px;
  border: 1.5px solid var(--accent);
  position: relative;
}
.mark::before {
  content: '';
  position: absolute;
  inset: 4px;
  background: var(--accent);
}
.brand-text {
  font-family: var(--font-mono);
  font-weight: 700;
  font-size: 1.1rem;
  letter-spacing: 0.04em;
  color: var(--text);
}
.sub { color: var(--accent); }
.links {
  display: flex;
  align-items: center;
  gap: 26px;
}
.links a {
  font-family: var(--font-mono);
  font-size: 0.82rem;
  color: var(--muted);
  transition: color 0.2s ease;
}
.links a:hover { color: var(--accent); }
.links a.gh {
  border: 1px solid var(--border-strong);
  padding: 6px 12px;
  color: var(--text);
}
.cta { display: none; }
@media (max-width: 860px) {
  .links {
    position: absolute;
    top: 64px;
    left: 0;
    right: 0;
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    padding: 16px 24px 22px;
    background: rgba(10, 22, 40, 0.96);
    border-bottom: 1px solid var(--border-strong);
    transform: translateY(-12px);
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.25s ease, transform 0.25s ease;
  }
  .links.open { transform: none; opacity: 1; pointer-events: auto; }
  .links a { padding: 10px 0; }
  .cta { display: inline-flex; }
}
</style>
