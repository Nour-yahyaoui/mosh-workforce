<script setup>
const stats = [
  { k: '1', v: 'CENTRAL BRAIN' },
  { k: '10+', v: 'CORE AGENTS' },
  { k: '50+', v: 'REUSABLE TOOLS' },
  { k: '∞', v: 'EXTENSIBILITY' }
]
</script>

<template>
  <section id="system" class="section">
    <div class="container">
      <div class="founder reveal">
        <div class="founder-card">
          <span class="label">FIG. 08 — THE SYSTEM</span>
          <div class="logo-block">
            <img src="/identity-mark.png" alt="" class="back-mark" aria-hidden="true" />
            <img src="/logo.png" alt="Mosh logo" class="logo" />
          </div>
          <h2>MOSH</h2>
          <p class="role">THE AI WORKFORCE OPERATING SYSTEM</p>
          <p class="bio">
            An AI Workforce Operating System that grows around how your business actually
            works. One brain that understands requests, a workforce of specialized agents,
            and a reusable ecosystem of tools, skills, and memory — engineered to build
            new capabilities on demand and contribute them back to your repository.
          </p>
          <a href="https://github.com/Nour-yahyaoui/mosh-workforce" target="_blank" rel="noopener" class="btn btn-primary">VIEW ON GITHUB ↗</a>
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
  position: relative;
  overflow: hidden;
}
.logo-block {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 130px;
  height: 130px;
  margin: 18px 0 20px;
  border: 1.5px solid var(--accent);
}
.back-mark {
  position: absolute;
  inset: 0;
  width: 86%;
  height: 86%;
  object-fit: contain;
  opacity: 0.12;
}
.logo {
  position: relative;
  width: 74%;
  height: 74%;
  object-fit: contain;
  filter: drop-shadow(0 0 10px rgba(224, 164, 88, 0.45));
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
.bio { color: var(--muted); font-size: 1rem; max-width: 560px; margin-bottom: 24px; }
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
