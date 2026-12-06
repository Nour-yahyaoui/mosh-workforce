<script setup>
const powers = [
  { id: 'P01', title: 'TOOL ECOSYSTEM', desc: 'Reusable capabilities shared across the workforce through a central registry — no agent re-invents the wheel.' },
  { id: 'P02', title: 'FACTORIES', desc: "When a capability doesn't exist, the Tool and Agent factories build it, test it, and register it automatically." },
  { id: 'P03', title: 'SKILLS', desc: 'Portable playbooks — reusable, composable across tasks — that define how to do a job well.' },
  { id: 'P04', title: 'MEMORY', desc: 'A dedicated agent remembers reviews and instructions. Every "this is good" becomes a rule for next time.' },
  { id: 'P05', title: 'CLOUD CONTRIBUTION', desc: 'The cloud server holds keys, secures the AI gateway, and opens pull requests so built capabilities land in your repo.' }
]
</script>

<template>
  <section class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="label">FIG. 07 — CAPABILITIES</span>
        <h2>WHAT MAKES POMPEI<br />DIFFERENT</h2>
      </div>
      <div class="pgrid">
        <div v-for="p in powers" :key="p.id" class="card power reveal">
          <div class="power-id">{{ p.id }}</div>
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
  gap: 16px;
}
.power-id {
  font-family: var(--font-mono);
  font-size: 0.72rem;
  color: var(--accent);
  letter-spacing: 0.1em;
  margin-bottom: 10px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--border);
}
.power h3 {
  font-family: var(--font-mono);
  font-size: 1.05rem;
  margin-bottom: 8px;
  letter-spacing: 0.02em;
}
.power p { color: var(--muted); font-size: 0.9rem; }
@media (max-width: 860px) { .pgrid { grid-template-columns: repeat(2, 1fr); } }
@media (max-width: 520px) { .pgrid { grid-template-columns: 1fr; } }
</style>
