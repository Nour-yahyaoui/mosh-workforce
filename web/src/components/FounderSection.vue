<script setup>
const stats = [
  { k: '1', v: 'Central brain' },
  { k: '10+', v: 'Core agents' },
  { k: '50+', v: 'Reusable tools' },
  { k: '∞', v: 'Extensibility' }
]
</script>

<template>
  <section id="founder" class="section">
    <div class="container">
      <div class="founder reveal">
        <div class="founder-card">
          <div class="initials">N</div>
          <h2>Nour Yahyaoui</h2>
          <p class="role">Founder · 19 · Tunisia</p>
          <p class="bio">
            Pompei is being built to solve a growing problem: businesses are drowning in
            repetitive work scattered across disconnected platforms. The goal is an AI
            workforce operating system that grows around how you actually work — one brain,
            one organized workforce, one ecosystem.
          </p>
        </div>

        <div class="stats">
          <div v-for="s in stats" :key="s.v" class="stat">
            <div class="stat-k gradient-text">{{ s.k }}</div>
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
  background: linear-gradient(180deg, var(--surface) 0%, var(--bg-2) 100%);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 40px;
  box-shadow: var(--shadow);
}
.initials {
  width: 64px; height: 64px;
  border-radius: 20px;
  background: var(--grad);
  color: #04121a;
  display: grid; place-items: center;
  font-size: 2rem; font-weight: 800;
  box-shadow: 0 0 40px -8px rgba(52, 227, 208, 0.6);
  margin-bottom: 20px;
}
.founder-card h2 { font-size: 1.8rem; letter-spacing: -0.02em; }
.role {
  color: var(--accent);
  font-family: var(--mono);
  font-size: 0.85rem;
  margin: 6px 0 16px;
}
.bio { color: var(--muted); font-size: 1.02rem; max-width: 560px; }
.stats {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
}
.stat {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 24px;
  text-align: center;
}
.stat-k { font-size: 2.2rem; font-weight: 800; }
.stat-v { color: var(--muted); font-size: 0.86rem; margin-top: 6px; }
@media (max-width: 820px) {
  .founder { grid-template-columns: 1fr; }
}
</style>
