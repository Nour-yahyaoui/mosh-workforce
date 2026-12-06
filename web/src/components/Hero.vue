<script setup>
const agents = [
  'Engineer', 'QA', 'Researcher', 'DevOps', 'Analyst',
  'Communicator', 'Video', 'Docs', 'Security', 'Operator'
]
</script>

<template>
  <section id="top" class="hero">
    <div class="container hero-grid">
      <div class="hero-copy reveal">
        <span class="pill"><span class="dot"></span> The AI Workforce Operating System</span>
        <h1>
          One brain.<br />
          <span class="gradient-text">A growing workforce.</span><br />
          An extensible ecosystem.
        </h1>
        <p class="lead">
          Pompei is a Rust-native operating system for AI workers. A central brain
          understands your request, coordinates specialized agents, uses reusable tools,
          and engineers new capabilities — building an AI workforce around your business,
          not the other way around.
        </p>
        <div class="actions">
          <a href="#video" class="btn btn-primary">▶ Watch Pompei</a>
          <a href="#idea" class="btn btn-ghost">Explore the idea</a>
        </div>
        <div class="founder-line">
          <span class="avatar">N</span>
          <span>Founded by <strong>Nour Yahyaoui</strong> · 19 · Tunisia</span>
        </div>
      </div>

      <div class="hero-visual reveal">
        <div class="core">
          <div class="core-ring"></div>
          <div class="core-ring r2"></div>
          <div class="core-dot">P</div>
        </div>
        <div class="orbit">
          <span v-for="(a, i) in agents" :key="a" class="node" :style="{ '--i': i }">{{ a }}</span>
        </div>
        <div class="orbit-line"></div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.hero { padding: 80px 0 60px; position: relative; }
.hero-grid {
  display: grid;
  grid-template-columns: 1.15fr 0.85fr;
  gap: 56px;
  align-items: center;
}
.hero-copy h1 {
  font-size: clamp(2.3rem, 6vw, 4rem);
  line-height: 1.04;
  letter-spacing: -0.03em;
  margin: 22px 0 20px;
  font-weight: 800;
}
.lead { color: var(--muted); font-size: 1.12rem; max-width: 540px; }
.actions { display: flex; gap: 14px; flex-wrap: wrap; margin: 30px 0 26px; }
.dot {
  width: 8px; height: 8px; border-radius: 50%;
  background: var(--accent);
  box-shadow: 0 0 12px var(--accent);
}
.founder-line {
  display: inline-flex; align-items: center; gap: 10px;
  color: var(--muted); font-size: 0.95rem;
}
.avatar {
  width: 30px; height: 30px; border-radius: 50%;
  background: var(--grad); color: #04121a;
  display: grid; place-items: center; font-weight: 800;
}

/* Visual: pulsing core + orbiting agents */
.hero-visual {
  position: relative;
  height: 380px;
  display: grid;
  place-items: center;
}
.core {
  position: relative;
  width: 120px; height: 120px;
  display: grid; place-items: center;
  z-index: 3;
}
.core-ring, .core-ring.r2 {
  position: absolute; inset: 0;
  border-radius: 50%;
  border: 1px solid var(--border-strong);
  animation: pulse 4s ease-in-out infinite;
}
.core-ring.r2 { animation-delay: 1.5s; }
.core-dot {
  width: 78px; height: 78px;
  border-radius: 22px;
  background: var(--grad);
  color: #04121a;
  display: grid; place-items: center;
  font-size: 2rem; font-weight: 800;
  box-shadow: 0 0 50px -6px rgba(52, 227, 208, 0.6);
}
@keyframes pulse {
  0%, 100% { transform: scale(1); opacity: 0.5; }
  50% { transform: scale(1.5); opacity: 0.15; }
}
.orbit {
  position: absolute;
  width: 340px; height: 340px;
  animation: spin 26s linear infinite;
}
.orbit-line {
  position: absolute;
  width: 300px; height: 300px;
  border-radius: 50%;
  border: 1px dashed var(--border);
}
.node {
  position: absolute;
  top: 50%; left: 50%;
  margin: -15px;
  width: 64px; height: 64px;
  border-radius: 16px;
  background: var(--surface-2);
  border: 1px solid var(--border-strong);
  display: grid; place-items: center;
  font-size: 0.72rem; font-weight: 600;
  color: var(--muted);
  transform:
    rotate(calc(var(--i) * 36deg)) translateY(-150px) rotate(calc(var(--i) * -36deg));
  animation: nodepulse 3s ease-in-out infinite;
  animation-delay: calc(var(--i) * 0.2s);
}
@keyframes nodepulse {
  0%, 100% { border-color: var(--border-strong); }
  50% { border-color: var(--accent); color: var(--text); }
}
@keyframes spin { to { transform: rotate(360deg); } }

@media (max-width: 860px) {
  .hero-grid { grid-template-columns: 1fr; gap: 36px; }
  .hero-visual { height: 320px; order: -1; }
  .orbit { width: 290px; height: 290px; }
  .orbit-line { width: 260px; height: 260px; }
  .node { transform: rotate(calc(var(--i) * 36deg)) translateY(-130px) rotate(calc(var(--i) * -36deg)); }
}
</style>
