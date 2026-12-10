<script setup>
import { tryMoshUrl } from '../deployment'
const nodes = [
  { x: '78%', y: '22%', n: 'ENG', d: 'engineer' },
  { x: '22%', y: '30%', n: 'QA', d: 'verify' },
  { x: '82%', y: '58%', n: 'RES', d: 'research' },
  { x: '18%', y: '62%', n: 'OPS', d: 'deploy' },
  { x: '70%', y: '82%', n: 'SEC', d: 'security' },
  { x: '30%', y: '84%', n: 'MEM', d: 'memory' }
]
</script>

<template>
  <section id="top" class="hero">
    <div class="container hero-grid">
      <div class="hero-copy reveal">
        <span class="label">FIG. 01 — THE WORKFORCE OS</span>
        <div class="hero-logo">
          <img src="/logo-mark.png" alt="" class="hero-mark" aria-hidden="true" />
          <img src="/logo.png" alt="Mosh logo" class="hero-identity emblem" />
        </div>
        <h1>
          ONE BRAIN.<br />
          <span class="hl">A WORKFORCE.</span><br />
          ONE SYSTEM.
        </h1>
        <p class="lead">
          Mosh is a Rust-native operating system for AI workers. A central brain
          understands your request, coordinates specialized agents, uses reusable tools,
          and engineers new capabilities — building an AI workforce around your business,
          not the other way around.
        </p>
        <div class="actions">
          <a :href="tryMoshUrl()" class="btn btn-primary">TRY MOSH ↗</a>
          <a href="#idea" class="btn btn-ghost">READ THE SPEC</a>
        </div>
        <p class="try-note">No install · agents run in the cloud · GitHub sign-in</p>
        <div class="repo-line">
          <span class="dot" aria-hidden="true"></span>
          <a href="https://github.com/Nour-yahyaoui/mosh-workforce" target="_blank" rel="noopener" class="mono">GITHUB REPO ↗</a>
        </div>
      </div>

      <div class="hero-diagram reveal">
        <div class="diagram">
          <!-- schematic connector lines -->
          <svg class="wires" viewBox="0 0 400 320" preserveAspectRatio="none" aria-hidden="true">
            <line x1="200" y1="160" x2="312" y2="71" />
            <line x1="200" y1="160" x2="88" y2="96" />
            <line x1="200" y1="160" x2="328" y2="186" />
            <line x1="200" y1="160" x2="72" y2="198" />
            <line x1="200" y1="160" x2="280" y2="262" />
            <line x1="200" y1="160" x2="120" y2="270" />
          </svg>
          <!-- central node -->
          <div class="core">
            <div class="core-ring"></div>
            <img src="/logo-mark.png" alt="Mosh logo" class="core-logo emblem" />
            <span class="core-tag">CORE · ORCHESTRATOR</span>
          </div>
          <!-- satellite nodes -->
          <div
            v-for="(n, i) in nodes"
            :key="i"
            class="node"
            :style="{ left: n.x, top: n.y }"
          >
            <span class="node-name">{{ n.n }}</span>
            <span class="node-desc">{{ n.d }}</span>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.hero { padding: 72px 0 56px; }
.hero-grid {
  display: grid;
  grid-template-columns: 1.1fr 0.9fr;
  gap: 48px;
  align-items: center;
}
.hero-copy h1 {
  font-family: var(--font-mono);
  font-size: clamp(2.1rem, 5.5vw, 3.6rem);
  line-height: 1.05;
  letter-spacing: -0.01em;
  margin: 22px 0 20px;
  font-weight: 700;
}
.hl { color: var(--accent); }
.hero-logo {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 96px;
  height: 96px;
  margin: 18px 0 8px;
}
.hero-mark {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: contain;
  opacity: 0.14;
}
.hero-identity {
  position: relative;
  width: 78%;
  height: 78%;
  object-fit: contain;
  filter: drop-shadow(0 0 16px var(--accent-dim));
}
.lead { color: var(--muted); font-size: 1.08rem; max-width: 540px; }
.try-note {
  font-family: var(--font-mono);
  font-size: 0.7rem;
  letter-spacing: 0.06em;
  color: var(--faint);
  margin-top: 12px;
}
.actions { display: flex; gap: 14px; flex-wrap: wrap; margin: 28px 0 24px; }
.repo-line {
  display: inline-flex; align-items: center; gap: 10px;
}
.repo-line .dot {
  width: 8px; height: 8px; border-radius: 0;
  background: var(--accent);
}
.repo-line a.mono {
  font-family: var(--font-mono);
  font-size: 0.78rem;
  letter-spacing: 0.08em;
  color: var(--accent);
  border: 1px solid var(--border-strong);
  padding: 6px 12px;
  transition: border-color 0.2s ease, background 0.2s ease;
}
.repo-line a.mono:hover {
  border-color: var(--accent);
  background: var(--surface-2);
}

/* schematic diagram */
.diagram {
  position: relative;
  height: 340px;
  border: 1px solid var(--border);
  background:
    linear-gradient(var(--grid) 1px, transparent 1px) 0 0 / 40px 40px,
    linear-gradient(90deg, var(--grid) 1px, transparent 1px) 0 0 / 40px 40px,
    var(--surface);
  border-radius: var(--radius);
  overflow: hidden;
}
/* faint M emblem as a backdrop motif */
.diagram::before {
  content: '';
  position: absolute;
  inset: 0;
  background-image: url('/logo-mark.png');
  background-repeat: no-repeat;
  background-position: center;
  background-size: 60% auto;
  opacity: 0.06;
  pointer-events: none;
}
.wires {
  position: absolute; inset: 0; width: 100%; height: 100%;
}
.wires line {
  stroke: var(--accent-dim);
  stroke-width: 1.5;
  stroke-dasharray: 5 4;
}
.core {
  position: absolute;
  left: 50%; top: 50%;
  transform: translate(-50%, -50%);
  width: 120px; height: 120px;
  display: flex; flex-direction: column;
  align-items: center; justify-content: center;
  background: var(--bg-2);
  border: 1.5px solid var(--accent);
  z-index: 2;
}
.core-ring {
  position: absolute;
  inset: -10px;
  border: 1px dashed var(--accent-dim);
  border-radius: 0;
  animation: spin 18s linear infinite;
}
.core-logo {
  width: 64px; height: 64px;
  object-fit: contain;
  filter: drop-shadow(0 0 14px var(--accent-dim));
}
.core-tag {
  font-family: var(--font-mono);
  font-size: 0.58rem;
  letter-spacing: 0.08em;
  color: var(--faint);
  margin-top: 2px;
}
.node {
  position: absolute;
  transform: translate(-50%, -50%);
  border: 1px solid var(--border-strong);
  background: var(--bg);
  padding: 8px 10px;
  display: flex; flex-direction: column;
  align-items: center; gap: 1px;
  z-index: 1;
  transition: border-color 0.25s ease, box-shadow 0.25s ease;
}
.node:hover {
  border-color: var(--accent);
  box-shadow: 0 0 0 1px var(--accent), 0 0 18px -4px var(--accent);
}
.node-name {
  font-family: var(--font-mono);
  font-size: 0.85rem; font-weight: 700;
  color: var(--text);
}
.node-desc {
  font-family: var(--font-mono);
  font-size: 0.58rem;
  letter-spacing: 0.06em;
  color: var(--faint);
  text-transform: uppercase;
}
@keyframes spin { to { transform: rotate(360deg); } }

@media (max-width: 860px) {
  .hero-grid { grid-template-columns: 1fr; gap: 32px; }
  .diagram { height: 300px; order: -1; }
}
</style>
