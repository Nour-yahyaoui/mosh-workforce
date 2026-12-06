<script setup>
const layers = [
  { icon: '🧠', name: 'Pompei Core', desc: 'The central brain — understanding, planning, decision-making, orchestration, verification.' },
  { icon: '👥', name: 'Agent Workforce', desc: 'Specialized AI workers, each with a responsibility, capabilities, and authorized tools.' },
  { icon: '🛠️', name: 'Tool Ecosystem', desc: 'Reusable technical capabilities, shared across agents via a central registry.' },
  { icon: '🏭', name: 'Factories', desc: 'Agent, Tool, and Skill factories that build, test, and register new capabilities.' },
  { icon: '🧠', name: 'Memory Layer', desc: 'A Memory Agent remembers reviews and instructions — every review becomes a rule.' },
  { icon: '☁️', name: 'Cloud Server', desc: 'Holds keys and the AI gateway, and contributes built capabilities back to your repo.' },
  { icon: '📘', name: 'Skill Layer', desc: 'Portable how-to playbooks, loaded by intent and composable across tasks.' },
  { icon: '🔒', name: 'Security & Runtime', desc: 'Permissions, sandboxing, credentials, scheduling, and observability for safe execution.' }
]
</script>

<template>
  <section id="architecture" class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="eyebrow">Architecture</span>
        <h2>Interconnected layers,<br /><span class="gradient-text">modular by design</span></h2>
        <p>Pompei is built as a set of layers that work together while keeping clear boundaries.</p>
      </div>

      <div class="arch-grid">
        <div v-for="l in layers" :key="l.name" class="card layer reveal">
          <div class="layer-icon">{{ l.icon }}</div>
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
  gap: 18px;
}
.layer-icon {
  font-size: 1.6rem;
  margin-bottom: 12px;
}
.layer h3 { font-size: 1.08rem; margin-bottom: 8px; }
.layer p { color: var(--muted); font-size: 0.92rem; }
@media (max-width: 980px) { .arch-grid { grid-template-columns: repeat(2, 1fr); } }
@media (max-width: 540px) { .arch-grid { grid-template-columns: 1fr; } }
</style>
