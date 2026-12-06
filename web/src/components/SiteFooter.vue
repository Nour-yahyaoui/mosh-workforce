<script setup>
const year = new Date().getFullYear()
</script>

<template>
  <footer class="foot">
    <div class="container foot-inner">
      <div class="brand">
        <img src="/logo-mark.png" alt="Mosh logo" class="mark emblem" aria-hidden="true" />
        <div>
          <strong class="mono">MOSH<span class="sub">.os</span></strong>
          <span class="tag mono">THE AI WORKFORCE OPERATING SYSTEM</span>
        </div>
      </div>
      <nav class="foot-links">
        <a href="#idea">01 / Idea</a>
        <a href="#architecture">02 / Architecture</a>
        <a href="#workforce">03 / Workforce</a>
        <a href="#system">04 / System</a>
        <a href="https://github.com/Nour-yahyaoui/mosh-workforce" target="_blank" rel="noopener">REPO ↗</a>
      </nav>
      <p class="copy mono">
        © {{ year }} MOSH — THE AI WORKFORCE OPERATING SYSTEM<br />
        RUST-NATIVE · ONE BRAIN · A GROWING WORKFORCE · ONE SYSTEM
      </p>
    </div>
  </footer>
</template>

<style scoped>
.foot {
  border-top: 1px solid var(--border);
  margin-top: 40px;
  padding: 44px 0 52px;
  background:
    radial-gradient(50% 100% at 50% 0%, var(--accent-dim), transparent 70%),
    color-mix(in srgb, var(--bg) 60%, transparent);
}
.foot-inner { display: flex; flex-direction: column; gap: 20px; align-items: center; text-align: center; }
.brand { display: flex; align-items: center; gap: 12px; }
.mark {
  width: 30px; height: 30px;
  object-fit: contain;
  filter: drop-shadow(0 0 8px var(--accent-dim));
}
.mono { font-family: var(--font-mono); }
.brand strong { font-size: 1.05rem; }
.sub { color: var(--accent); }
.tag { display: block; color: var(--muted); font-size: 0.72rem; letter-spacing: 0.06em; }
.foot-links { display: flex; gap: 20px; flex-wrap: wrap; justify-content: center; }
.foot-links a { font-family: var(--font-mono); font-size: 0.8rem; color: var(--muted); }
.foot-links a:hover { color: var(--accent); }
.copy { color: var(--faint); font-size: 0.74rem; line-height: 1.8; letter-spacing: 0.04em; }
</style>
