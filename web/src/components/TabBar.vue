<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import { tryMoshUrl } from '../deployment'

// A phone gets the four places the page actually has, plus the one action it exists for. The
// page's own scroll currently tells you where you are; a fixed bar has to say it too, or the
// highlight is worse than no bar at all.
const tabs = [
  { href: '#top', label: 'Top', mark: '01' },
  { href: '#idea', label: 'Idea', mark: '02' },
  { href: '#workforce', label: 'Crew', mark: '03' },
  { href: '#try', label: 'Try', mark: '04' }
]

const active = ref('#top')
let observer = null

onMounted(() => {
  const sections = tabs
    .map((t) => document.querySelector(t.href))
    .filter(Boolean)
  observer = new IntersectionObserver(
    (entries) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) active.value = '#' + entry.target.id
      })
    },
    { rootMargin: '-45% 0px -45% 0px', threshold: 0 }
  )
  sections.forEach((section) => observer.observe(section))
})

onUnmounted(() => observer?.disconnect())
</script>

<template>
  <nav class="tabbar" aria-label="Mobile navigation">
    <a
      v-for="t in tabs"
      :key="t.href"
      class="tab"
      :class="{ active: active === t.href }"
      :href="t.href"
      :aria-current="active === t.href ? 'page' : undefined"
    >
      <span class="tab-mark" aria-hidden="true">{{ t.mark }}</span>
      <span class="tab-label">{{ t.label }}</span>
    </a>
    <a class="tab try-tab" :href="tryMoshUrl()">
      <span class="tab-mark" aria-hidden="true">↗</span>
      <span class="tab-label">Try Mosh</span>
    </a>
  </nav>
</template>

<style scoped>
/* Hidden by default: a desktop page is read by scrolling, and a phone page is held by a thumb. */
.tabbar { display: none; }

@media (max-width: 720px) {
  /* A thumb reaches the bottom of a phone, so the one action the page exists for lives there,
     labelled, rather than in a hamburger that has to be found first. */
  .tabbar {
    display: grid;
    grid-template-columns: repeat(4, 1fr) 1.25fr;
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 60;
    padding: 6px 8px calc(6px + env(safe-area-inset-bottom));
    gap: 4px;
    background: color-mix(in srgb, var(--bg) 92%, transparent);
    backdrop-filter: blur(14px);
    -webkit-backdrop-filter: blur(14px);
    border-top: 1px solid var(--border-strong);
  }
  .tab {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    min-height: 48px;
    color: var(--faint);
    font-family: var(--font-mono);
    border-radius: 6px;
    transition: color 0.2s ease, background 0.2s ease;
  }
  .tab-mark { font-size: 0.66rem; letter-spacing: 0.1em; }
  .tab-label { font-size: 0.6rem; letter-spacing: 0.08em; text-transform: uppercase; }
  .tab.active { color: var(--accent); background: var(--surface); }
  .try-tab {
    color: #0a0e17;
    background: var(--accent);
    font-weight: 700;
  }
  .try-tab .tab-label { letter-spacing: 0.06em; }
}
</style>
