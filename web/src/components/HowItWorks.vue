<script setup>
const steps = [
  { n: '01', title: 'Understand', desc: 'Pompei Core receives the request and understands the objective, asking for clarification when needed.' },
  { n: '02', title: 'Plan', desc: 'The request is decomposed into smaller tasks with their dependencies identified.' },
  { n: '03', title: 'Decide', desc: 'For each task, Pompei chooses to execute directly, use a tool, or delegate to a specialized agent.' },
  { n: '04', title: 'Coordinate', desc: 'Tasks are assigned, parallel work runs, dependencies are managed, and failures are handled.' },
  { n: '05', title: 'Verify', desc: 'Results are checked against the original request before the outcome is delivered.' },
  { n: '06', title: 'Deliver', desc: 'The final result is presented — and any new capability is contributed back to the repo.' }
]
</script>

<template>
  <section class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="eyebrow">How it works</span>
        <h2>One request.<br /><span class="gradient-text">A coordinated flow.</span></h2>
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
  gap: 22px;
}
.step {
  position: relative;
  background: linear-gradient(180deg, var(--surface) 0%, var(--bg-2) 100%);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 26px;
  transition: transform 0.3s ease, border-color 0.3s ease;
}
.step:hover { transform: translateY(-4px); border-color: var(--border-strong); }
.step-n {
  font-family: var(--mono);
  font-size: 0.85rem;
  color: var(--accent);
  margin-bottom: 12px;
}
.step h3 { font-size: 1.2rem; margin-bottom: 8px; }
.step p { color: var(--muted); font-size: 0.94rem; }
.arrow {
  position: absolute;
  right: -20px; top: 50%;
  transform: translateY(-50%);
  color: var(--accent);
  font-size: 1.4rem;
  opacity: 0.5;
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
