<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import { tryMoshUrl } from '../deployment'

const scrolled = ref(false)
const open = ref(false)
const theme = ref('dark')

const links = [
  { href: '#idea', label: '01 / Idea' },
  { href: '#architecture', label: '02 / Architecture' },
  { href: '#workforce', label: '03 / Workforce' },
  { href: '#system', label: '04 / System' },
  { href: '#try', label: '05 / Try' }
]

const applyTheme = (t) => {
  theme.value = t
  document.documentElement.setAttribute('data-theme', t)
  try { localStorage.setItem('mosh-theme', t) } catch (e) {}
}

const toggleTheme = () => applyTheme(theme.value === 'dark' ? 'light' : 'dark')

onMounted(() => {
  window.addEventListener('scroll', onScroll, { passive: true })
  // Prefer saved choice, else follow system.
  let saved = 'dark'
  try { saved = localStorage.getItem('mosh-theme') || 'dark' } catch (e) {}
  if (!saved) {
    saved = window.matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark'
  }
  applyTheme(saved)
})

const onScroll = () => (scrolled.value = window.scrollY > 12)
onUnmounted(() => window.removeEventListener('scroll', onScroll))
</script>

<template>
  <header class="nav" :class="{ scrolled }">
    <div class="container nav-inner">
      <a href="#top" class="brand">
        <img src="/logo-mark.png" alt="Mosh logo" class="mark emblem" aria-hidden="true" />
        <span class="brand-text">MOSH<span class="sub">.os</span></span>
      </a>
      <nav class="links" :class="{ open }">
        <a v-for="l in links" :key="l.href" :href="l.href" @click="open = false">{{ l.label }}</a>
        <a :href="tryMoshUrl()" class="try-link">TRY MOSH ↗</a>
        <a href="https://github.com/Nour-yahyaoui/mosh-workforce" target="_blank" rel="noopener" class="gh">REPO ↗</a>
      </nav>
      <div class="nav-actions">
        <button class="theme-toggle" @click="toggleTheme" :aria-label="theme === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'">
          <span v-if="theme === 'dark'" aria-hidden="true">☀</span>
          <span v-else aria-hidden="true">☾</span>
        </button>
        <button class="btn btn-primary cta" @click="open = !open">MENU</button>
      </div>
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
  background: color-mix(in srgb, var(--bg) 85%, transparent);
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
  width: 26px;
  height: 26px;
  object-fit: contain;
  filter: drop-shadow(0 0 6px var(--accent-dim));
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
.links a.try-link {
  border: 1px solid var(--accent);
  background: var(--accent);
  color: #0a0e17;
  font-weight: 700;
  padding: 7px 12px;
}
.links a.try-link:hover { color: #0a0e17; box-shadow: 0 0 0 3px var(--accent-dim); }
.links a.gh {
  border: 1px solid var(--border-strong);
  padding: 6px 12px;
  color: var(--text);
}
.nav-actions {
  display: flex;
  align-items: center;
  gap: 10px;
}
.theme-toggle {
  width: 38px;
  height: 38px;
  display: grid;
  place-items: center;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text);
  font-size: 1rem;
  cursor: pointer;
  transition: border-color 0.2s ease, background 0.2s ease, color 0.2s ease;
}
.theme-toggle:hover {
  border-color: var(--accent);
  color: var(--accent);
  background: var(--surface);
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
    background: color-mix(in srgb, var(--bg) 96%, transparent);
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
