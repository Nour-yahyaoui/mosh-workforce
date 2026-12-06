<script setup>
const powers = [
  { icon: '🧱', title: 'Tool Ecosystem', desc: 'Reusable capabilities shared across the workforce through a central registry — no agent re-invents the wheel.' },
  { icon: '🏭', title: 'Factories', desc: "When a capability doesn't exist, the Tool and Agent factories build it, test it, and register it automatically." },
  { icon: '🧵', title: 'Skills', desc: 'Portable playbooks — reusable, composable, and composable across tasks — that define how to do a job well.' },
  { icon: '🧠', title: 'Memory', desc: 'A dedicated agent remembers reviews and instructions. Every "this is good" becomes a rule for next time.' },
  { icon: '☁️', title: 'Cloud Contribution', desc: 'The cloud server holds keys, secures the AI gateway, and opens pull requests so built capabilities land in your repo.' }
]
</script>

<template>
  <section class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="eyebrow">Superpowers</span>
        <h2>What makes Pompei <span class="gradient-text">different</span></h2>
      </div>
      <div class="pgrid">
        <div v-for="p in powers" :key="p.title" class="card power reveal">
          <div class="power-icon">{{ p.icon }}</div>
          <h3>{{ p.title }}</h3>
          <p>{{ p.desc }}</p>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.pgrid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 18px;
}
.power-icon { font-size: 1.8rem; margin-bottom: 12px; }
.power h3 { font-size: 1.15rem; margin-bottom: 8px; }
.power p { color: var(--muted); font-size: 0.94rem; }
@media (max-width: 860px) { .pgrid { grid-template-columns: repeat(2, 1fr); } }
@media (max-width: 520px) { .pgrid { grid-template-columns: 1fr; } }
</style>
