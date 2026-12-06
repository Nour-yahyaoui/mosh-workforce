<script setup>
const year = new Date().getFullYear()
</script>

<template>
  <footer class="foot">
    <div class="container foot-inner">
      <div class="brand">
        <span class="mark" aria-hidden="true"></span>
        <div>
          <strong class="mono">POMPEI<span class="sub">.os</span></strong>
          <span class="tag mono">THE AI WORKFORCE OPERATING SYSTEM</span>
        </div>
      </div>
      <nav class="foot-links">
        <a href="#idea">01 / Idea</a>
        <a href="#architecture">02 / Architecture</a>
        <a href="#workforce">03 / Workforce</a>
        <a href="#founder">04 / Founder</a>
        <a href="https://github.com/Nour-yahyaoui/pompei-workforce" target="_blank" rel="noopener">REPO ↗</a>
      </nav>
      <p class="copy mono">
        © {{ year }} POMPEI · BUILT BY NOUR YAHYAOUI<br />
        RUST-NATIVE AI WORKFORCE OS — ONE BRAIN, A GROWING WORKFORCE, ONE SYSTEM.
      </p>
    </div>
  </footer>
</template>

<style scoped>
.foot {
  border-top: 1px solid var(--border);
  margin-top: 40px;
  padding: 44px 0 52px;
  background: rgba(10, 22, 40, 0.6);
}
.foot-inner { display: flex; flex-direction: column; gap: 20px; align-items: center; text-align: center; }
.brand { display: flex; align-items: center; gap: 12px; }
.mark {
  width: 22px; height: 22px;
  border: 1.5px solid var(--accent);
  position: relative;
}
.mark::before { content: ''; position: absolute; inset: 4px; background: var(--accent); }
.mono { font-family: var(--font-mono); }
.brand strong { font-size: 1.05rem; }
.sub { color: var(--accent); }
.tag { display: block; color: var(--muted); font-size: 0.72rem; letter-spacing: 0.06em; }
.foot-links { display: flex; gap: 20px; flex-wrap: wrap; justify-content: center; }
.foot-links a { font-family: var(--font-mono); font-size: 0.8rem; color: var(--muted); }
.foot-links a:hover { color: var(--accent); }
.copy { color: var(--faint); font-size: 0.74rem; line-height: 1.8; letter-spacing: 0.04em; }
</style>
