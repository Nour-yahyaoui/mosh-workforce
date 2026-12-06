<script setup>
const year = new Date().getFullYear()
</script>

<template>
  <footer class="foot">
    <div class="container foot-inner">
      <div class="brand">
        <span class="logo" aria-hidden="true"></span>
        <div>
          <strong>Pompei</strong>
          <span class="tag">The AI Workforce Operating System</span>
        </div>
      </div>
      <nav class="foot-links">
        <a href="#idea">Idea</a>
        <a href="#architecture">Architecture</a>
        <a href="#workforce">Workforce</a>
        <a href="#founder">Founder</a>
        <a href="https://github.com/Nour-yahyaoui/pompei-workforce" target="_blank" rel="noopener">GitHub</a>
      </nav>
      <p class="copy">
        © {{ year }} Pompei · Built by Nour Yahyaoui.
        <br />
        A Rust-native AI Workforce OS — one brain, a growing workforce, an extensible ecosystem.
      </p>
    </div>
  </footer>
</template>

<style scoped>
.foot {
  border-top: 1px solid var(--border);
  margin-top: 40px;
  padding: 48px 0 56px;
  background: rgba(7, 10, 18, 0.6);
}
.foot-inner { display: flex; flex-direction: column; gap: 22px; align-items: center; text-align: center; }
.brand { display: flex; align-items: center; gap: 12px; }
.brand .logo { width: 24px; height: 24px; border-radius: 8px; background: var(--grad); }
.brand strong { font-size: 1.1rem; }
.brand .tag { display: block; color: var(--muted); font-size: 0.8rem; }
.foot-links { display: flex; gap: 20px; flex-wrap: wrap; justify-content: center; }
.foot-links a { color: var(--muted); font-size: 0.9rem; }
.foot-links a:hover { color: var(--text); }
.copy { color: var(--faint); font-size: 0.85rem; line-height: 1.7; }
</style>
