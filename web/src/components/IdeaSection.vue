<template>
  <section id="idea" class="section">
    <div class="container">
      <div class="section-head reveal">
        <span class="label">FIG. 03 — THE PROBLEM</span>
        <h2>DON'T ADAPT YOUR BUSINESS<br />TO AI. BUILD A WORKFORCE<br />AROUND IT.</h2>
      </div>

      <div class="idea-grid">
        <div class="card reveal">
          <div class="card-no">A</div>
          <h3>THE PROBLEM</h3>
          <p>
            Businesses run on many disconnected systems — email, CRM, websites,
            databases, internal tools, project platforms. People drown in repetitive
            work, transferring information between platforms and coordinating
            operations by hand.
          </p>
          <p>
            Traditional automation needs predefined workflows. Traditional AI
            assistants answer questions but aren't built to operate as an
            organized workforce.
          </p>
        </div>

        <div class="card reveal">
          <div class="card-no">B</div>
          <h3>THE POMPEI ANSWER</h3>
          <p>
            Pompei brings these together into one ecosystem: a central brain that
            understands requests, a dynamic workforce of specialized agents, a
            reusable tool ecosystem, and the ability to engineer new agents and
            tools when a capability is missing.
          </p>
          <p>
            The long-term vision is an extensible operating environment for AI
            workers that grows around your actual operations.
          </p>
        </div>
      </div>

      <div class="quote reveal">
        <span class="quote-mark">“</span>
        <p>ONE REQUEST IN. A COORDINATED WORKFORCE OUT.<br />PLAN. DELEGATE. EXECUTE. VERIFY. DELIVER.</p>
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
.card-no {
  font-family: var(--font-mono);
  font-size: 0.85rem;
  font-weight: 700;
  color: var(--accent);
  border: 1px solid var(--accent);
  width: 34px; height: 34px;
  display: grid; place-items: center;
  margin-bottom: 16px;
}
.card h3 {
  font-family: var(--font-mono);
  font-size: 1.2rem;
  margin-bottom: 12px;
  letter-spacing: 0.02em;
}
.card p { color: var(--muted); margin-bottom: 12px; font-size: 0.98rem; }
.card p:last-child { margin-bottom: 0; }
.quote {
  margin-top: 40px;
  text-align: center;
  font-family: var(--font-mono);
  font-size: 1.1rem;
  font-weight: 600;
  color: var(--text);
  padding: 30px;
  border: 1px solid var(--border);
  background: rgba(34, 211, 238, 0.03);
  position: relative;
}
.quote-mark {
  position: absolute;
  top: 8px; left: 18px;
  font-size: 3rem;
  color: var(--accent);
  opacity: 0.4;
}
@media (max-width: 720px) { .idea-grid { grid-template-columns: 1fr; } }
</style>
