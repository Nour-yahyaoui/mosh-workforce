<script setup>
const agents = [
  { icon: '🛠️', name: 'Engineer', role: 'Writes, builds, compiles, and tests real code and systems.' },
  { icon: '🧪', name: 'QA & Reviewer', role: 'Reviews, tests, and verifies outcomes for correctness.' },
  { icon: '🔍', name: 'Researcher', role: 'Gathers information, reads, summarizes, and reports findings.' },
  { icon: '🚀', name: 'DevOps & Deploy', role: 'Handles deployment, containers, servers, and CI/CD.' },
  { icon: '📊', name: 'Analyst', role: 'Analyzes data, runs queries, and produces insights.' },
  { icon: '💬', name: 'Communicator', role: 'Writes messages, replies, and professional communication.' },
  { icon: '🎬', name: 'Video & Media', role: 'Plans, scripts, and renders video and animation.' },
  { icon: '📄', name: 'Docs & Knowledge', role: 'Creates and maintains documentation and knowledge bases.' },
  { icon: '🛡️', name: 'Security', role: 'Reviews permissions, vulnerabilities, and safe execution.' },
  { icon: '⚙️', name: 'Operator', role: 'Orchestrates workflows and manages the operations side.' }
]
</script>

<template>
  <section id="workforce" class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="eyebrow">The workforce</span>
        <h2>A <span class="gradient-text">team of specialized agents</span><br />ready to be organized</h2>
        <p>Pompei ships with a core set of agents and can engineer new ones when you need a role that doesn't yet exist.</p>
      </div>

      <div class="agent-grid">
        <div v-for="a in agents" :key="a.name" class="card agent reveal">
          <div class="agent-icon">{{ a.icon }}</div>
          <h3>{{ a.name }}</h3>
          <p>{{ a.role }}</p>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.agent-grid {
  display: grid;
  grid-template-columns: repeat(5, 1fr);
  gap: 16px;
}
.agent-icon { font-size: 1.7rem; margin-bottom: 10px; }
.agent h3 { font-size: 1rem; margin-bottom: 7px; }
.agent p { color: var(--muted); font-size: 0.86rem; }
@media (max-width: 980px) { .agent-grid { grid-template-columns: repeat(3, 1fr); } }
@media (max-width: 560px) { .agent-grid { grid-template-columns: repeat(2, 1fr); } }
</style>
