<template>
  <section id="idea" class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="eyebrow">The idea</span>
        <h2>Don't adapt your business to AI.<br /><span class="gradient-text">Build an AI workforce around it.</span></h2>
      </div>

      <div class="idea-grid">
        <div class="card reveal">
          <h3>The problem</h3>
          <p>
            Businesses run on many disconnected systems — email, CRM, websites, databases,
            internal tools, project platforms. People drown in repetitive work, transferring
            information between platforms and coordinating operations by hand.
          </p>
          <p>
            Traditional automation needs predefined workflows. Traditional AI assistants
            answer questions but aren't built to operate as an organized workforce.
          </p>
        </div>

        <div class="card reveal">
          <h3>The Pompei answer</h3>
          <p>
            Pompei brings these together into one ecosystem: a central brain that understands
            requests, a dynamic workforce of specialized agents, a reusable tool ecosystem,
            and the ability to engineer new agents and tools when a capability is missing.
          </p>
          <p>
            The long-term vision is simple — an extensible operating environment for AI workers
            that grows around your actual operations.
          </p>
        </div>
      </div>

      <div class="quote reveal">
        <p>“One request in. A coordinated workforce out. Pompei plans, delegates, executes, verifies, and delivers.”</p>
      </div>
    </div>
  </section>
</template>

<style scoped>
.idea-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 22px;
}
.card h3 {
  font-size: 1.3rem;
  margin-bottom: 12px;
  display: flex;
  align-items: center;
  gap: 10px;
}
.card h3::before {
  content: '';
  width: 10px; height: 10px;
  border-radius: 50%;
  background: var(--grad);
}
.card p { color: var(--muted); margin-bottom: 12px; }
.card p:last-child { margin-bottom: 0; }
.quote {
  margin-top: 40px;
  text-align: center;
  font-size: 1.25rem;
  font-weight: 600;
  color: var(--text);
  padding: 26px;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: rgba(120, 140, 200, 0.04);
}
@media (max-width: 720px) {
  .idea-grid { grid-template-columns: 1fr; }
}
</style>
