<script setup>
const agents = [
  { id: 'A01', name: 'ENGINEER', role: 'Writes, builds, compiles, and tests real code and systems.' },
  { id: 'A02', name: 'QA / REVIEWER', role: 'Reviews, tests, and verifies outcomes for correctness.' },
  { id: 'A03', name: 'RESEARCHER', role: 'Gathers information, reads, summarizes, and reports findings.' },
  { id: 'A04', name: 'DEVOPS', role: 'Handles deployment, containers, servers, and CI/CD.' },
  { id: 'A05', name: 'ANALYST', role: 'Analyzes data, runs queries, and produces insights.' },
  { id: 'A06', name: 'COMMUNICATOR', role: 'Writes messages, replies, and professional communication.' },
  { id: 'A07', name: 'MEDIA', role: 'Plans, scripts, and renders video and animation.' },
  { id: 'A08', name: 'DOCS', role: 'Creates and maintains documentation and knowledge bases.' },
  { id: 'A09', name: 'SECURITY', role: 'Reviews permissions, vulnerabilities, and safe execution.' },
  { id: 'A10', name: 'OPERATOR', role: 'Orchestrates workflows and manages the operations side.' }
]
</script>

<template>
  <section id="workforce" class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="label">FIG. 06 — WORKFORCE</span>
        <h2>A TEAM OF SPECIALIZED<br />AGENTS, ORGANIZED</h2>
        <p>Pompei ships with a core set of agents and can engineer new ones when you need a role that doesn't yet exist.</p>
      </div>

      <div class="agent-grid">
        <div v-for="a in agents" :key="a.id" class="card agent reveal">
          <div class="agent-id">{{ a.id }}</div>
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
  gap: 14px;
}
.agent-id {
  font-family: var(--font-mono);
  font-size: 0.66rem;
  color: var(--accent);
  letter-spacing: 0.1em;
  margin-bottom: 10px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--border);
}
.agent h3 {
  font-family: var(--font-mono);
  font-size: 0.92rem;
  margin-bottom: 7px;
  letter-spacing: 0.02em;
}
.agent p { color: var(--muted); font-size: 0.82rem; }
@media (max-width: 980px) { .agent-grid { grid-template-columns: repeat(3, 1fr); } }
@media (max-width: 560px) { .agent-grid { grid-template-columns: repeat(2, 1fr); } }
</style>
