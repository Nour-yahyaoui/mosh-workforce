<script setup>
const stats = [
  { k: '1', v: 'CENTRAL BRAIN' },
  { k: '10+', v: 'CORE AGENTS' },
  { k: '50+', v: 'REUSABLE TOOLS' },
  { k: '∞', v: 'EXTENSIBILITY' }
]
</script>

<template>
  <section id="founder" class="section">
    <div class="container">
      <div class="founder reveal">
        <div class="founder-card">
          <span class="label">FIG. 08 — FOUNDER</span>
          <div class="initials">N</div>
          <h2>NOUR YAHYAOUI</h2>
          <p class="role">FOUNDER · 19 · TUNISIA</p>
          <p class="bio">
            Pompei is being built to solve a growing problem: businesses are drowning in
            repetitive work scattered across disconnected platforms. The goal is an AI
            workforce operating system that grows around how you actually work — one brain,
            one organized workforce, one ecosystem.
          </p>
        </div>

        <div class="stats">
          <div v-for="s in stats" :key="s.v" class="stat">
            <div class="stat-k">{{ s.k }}</div>
            <div class="stat-v">{{ s.v }}</div>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.founder {
  display: grid;
  grid-template-columns: 1.4fr 1fr;
  gap: 26px;
  align-items: center;
}
.founder-card {
  background: var(--surface);
  border: 1px solid var(--border);
  padding: 40px;
  box-shadow: var(--shadow);
}
.initials {
  width: 56px; height: 56px;
  border: 1.5px solid var(--accent);
  display: grid; place-items: center;
  font-family: var(--font-mono);
  font-size: 1.8rem; font-weight: 700;
  color: var(--accent);
  margin: 18px 0 20px;
}
.founder-card h2 {
  font-family: var(--font-mono);
  font-size: 1.7rem;
  letter-spacing: 0.02em;
}
.role {
  font-family: var(--font-mono);
  font-size: 0.78rem;
  color: var(--accent);
  letter-spacing: 0.08em;
  margin: 6px 0 16px;
}
.bio { color: var(--muted); font-size: 1rem; max-width: 560px; }
.stats {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
}
.stat {
  background: var(--surface);
  border: 1px solid var(--border);
  padding: 22px;
  text-align: center;
}
.stat-k {
  font-family: var(--font-mono);
  font-size: 2rem; font-weight: 700;
  color: var(--accent);
}
.stat-v {
  font-family: var(--font-mono);
  font-size: 0.72rem;
  letter-spacing: 0.08em;
  color: var(--muted);
  margin-top: 6px;
}
@media (max-width: 820px) { .founder { grid-template-columns: 1fr; } }
</style>
