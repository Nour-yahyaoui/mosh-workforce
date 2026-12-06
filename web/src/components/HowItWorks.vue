<script setup>
const steps = [
  { n: '01', title: 'UNDERSTAND', desc: 'Pompei Core receives the request and understands the objective, asking for clarification when needed.' },
  { n: '02', title: 'PLAN', desc: 'The request is decomposed into smaller tasks with their dependencies identified.' },
  { n: '03', title: 'DECIDE', desc: 'For each task, Pompei chooses to execute directly, use a tool, or delegate to a specialized agent.' },
  { n: '04', title: 'COORDINATE', desc: 'Tasks are assigned, parallel work runs, dependencies are managed, and failures are handled.' },
  { n: '05', title: 'VERIFY', desc: 'Results are checked against the original request before the outcome is delivered.' },
  { n: '06', title: 'DELIVER', desc: 'The final result is presented — and any new capability is contributed back to the repo.' }
]
</script>

<template>
  <section class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="label">FIG. 05 — WORKFLOW</span>
        <h2>ONE REQUEST.<br />A COORDINATED FLOW.</h2>
      </div>

      <div class="flow">
        <div v-for="(s, i) in steps" :key="s.n" class="step reveal">
          <div class="step-n">{{ s.n }}</div>
          <h3>{{ s.title }}</h3>
          <p>{{ s.desc }}</p>
          <div v-if="i < steps.length - 1" class="arrow" aria-hidden="true">→</div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.flow {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 18px;
}
.step {
  position: relative;
  background: var(--surface);
  border: 1px solid var(--border);
  padding: 24px;
  transition: border-color 0.3s ease, transform 0.3s ease;
}
.step:hover {
  border-color: var(--border-strong);
  transform: translate(2px, -2px);
  box-shadow: -3px -3px 0 0 var(--accent-dim);
}
.step-n {
  font-family: var(--font-mono);
  font-size: 0.85rem;
  color: var(--accent);
  letter-spacing: 0.1em;
  margin-bottom: 12px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--border);
}
.step h3 {
  font-family: var(--font-mono);
  font-size: 1.1rem;
  margin-bottom: 8px;
  letter-spacing: 0.02em;
}
.step p { color: var(--muted); font-size: 0.92rem; }
.arrow {
  position: absolute;
  right: -18px; top: 50%;
  transform: translateY(-50%);
  color: var(--accent);
  font-size: 1.3rem;
  font-family: var(--font-mono);
}
@media (max-width: 900px) {
  .flow { grid-template-columns: repeat(2, 1fr); }
  .step:nth-child(3n) .arrow { display: none; }
}
@media (max-width: 560px) {
  .flow { grid-template-columns: 1fr; }
  .arrow { display: none !important; }
}
</style>
