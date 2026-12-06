<script setup>
const layers = [
  { id: '01', name: 'POMPEI CORE', desc: 'The central brain — understanding, planning, decision-making, orchestration, verification.' },
  { id: '02', name: 'AGENT WORKFORCE', desc: 'Specialized AI workers, each with a responsibility, capabilities, and authorized tools.' },
  { id: '03', name: 'TOOL ECOSYSTEM', desc: 'Reusable technical capabilities, shared across agents via a central registry.' },
  { id: '04', name: 'FACTORIES', desc: 'Agent, Tool, and Skill factories that build, test, and register new capabilities.' },
  { id: '05', name: 'MEMORY LAYER', desc: 'A Memory Agent remembers reviews and instructions — every review becomes a rule.' },
  { id: '06', name: 'CLOUD SERVER', desc: 'Holds keys and the AI gateway, and contributes built capabilities back to your repo.' },
  { id: '07', name: 'SKILL LAYER', desc: 'Portable how-to playbooks, loaded by intent and composable across tasks.' },
  { id: '08', name: 'SECURITY & RUNTIME', desc: 'Permissions, sandboxing, credentials, scheduling, and observability for safe execution.' }
]
</script>

<template>
  <section id="architecture" class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="label">FIG. 04 — ARCHITECTURE</span>
        <h2>INTERCONNECTED LAYERS<br />MODULAR BY DESIGN</h2>
        <p>Pompei is built as a set of layers that work together while keeping clear boundaries.</p>
      </div>

      <div class="arch-grid">
        <div v-for="l in layers" :key="l.id" class="card layer reveal">
          <div class="layer-id">{{ l.id }}</div>
          <h3>{{ l.name }}</h3>
          <p>{{ l.desc }}</p>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.arch-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 16px;
}
.layer-id {
  font-family: var(--font-mono);
  font-size: 0.72rem;
  color: var(--accent);
  letter-spacing: 0.1em;
  margin-bottom: 10px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--border);
}
.layer h3 {
  font-family: var(--font-mono);
  font-size: 1rem;
  margin-bottom: 8px;
  letter-spacing: 0.01em;
}
.layer p { color: var(--muted); font-size: 0.88rem; }
@media (max-width: 980px) { .arch-grid { grid-template-columns: repeat(2, 1fr); } }
@media (max-width: 540px) { .arch-grid { grid-template-columns: 1fr; } }
</style>
