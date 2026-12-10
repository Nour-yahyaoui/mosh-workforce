<script setup>
import { ref } from 'vue'
import { APP_URL, tryMoshUrl } from '../deployment'

// The three things a person actually gets to do in the trial, said as things rather than
// features. Each one becomes a real, addressable entry point into the hosted workspace.
const outcomes = [
  {
    id: 'plan',
    tag: 'PLAN',
    title: 'Describe it. Get a decision.',
    body: 'One prompt, one short answer: what to build, what to skip, and whether the idea holds. No install, no model keys, no local agents.',
    icon: 'brain'
  },
  {
    id: 'build',
    tag: 'BUILD',
    title: 'Watch a workforce build it.',
    body: 'Specialists split the work, produce real files, and a page you can run in the browser beside the conversation — rendered, not described.',
    icon: 'layers'
  },
  {
    id: 'phone',
    tag: 'MOBILE',
    title: 'Carry it in a pocket.',
    body: 'The same workspace on a phone, with a tab bar your thumb can reach, a preview sheet, and your work waiting where you left it.',
    icon: 'phone'
  }
]

const runtimes = [
  { k: 'Agents', v: 'cloud' },
  { k: 'Install', v: 'none' },
  { k: 'Model keys', v: 'ours' },
  { k: 'Start', v: 'GitHub' }
]

const copied = ref(false)
const shared = ref(false)
// Sending yourself the page is how somebody actually gets from a laptop to a phone; a QR code
// would need a library and a camera, and the share sheet is already in every browser.
const share = async () => {
  const data = { title: 'Mosh — try the workforce', text: 'Try Mosh: no install, agents run in the cloud.', url: window.location.href }
  try {
    if (navigator.share) await navigator.share(data)
    else await navigator.clipboard.writeText(`${data.text} ${data.url}`)
    shared.value = true
    setTimeout(() => (shared.value = false), 1800)
  } catch (e) {
    shared.value = false
  }
}
const copy = async () => {
  try {
    await navigator.clipboard.writeText(APP_URL)
    copied.value = true
    setTimeout(() => (copied.value = false), 1800)
  } catch (e) {
    copied.value = false
  }
}
</script>

<template>
  <section id="try" class="section try">
    <div class="container">
      <div class="section-head reveal">
        <span class="label">FIG. 06 — TRY IT</span>
        <h2>NO INSTALL.<br /><span class="hl">JUST THE WORKFORCE.</span></h2>
        <p>
          The full workspace runs in the cloud: the brain, the agents, the files and the preview.
          Sign in with GitHub and it is yours — nothing to download, nothing to configure, and no
          keys of your own to paste.
        </p>
      </div>

      <div class="try-grid">
        <div class="launch reveal">
          <div class="launch-head">
            <span class="pulse" aria-hidden="true"></span>
            <span class="launch-state">HOSTED · LIVE</span>
          </div>
          <p class="launch-title">Open the workspace</p>
          <a class="launch-cta" :href="tryMoshUrl()">
            <span>TRY MOSH</span>
            <span aria-hidden="true">↗</span>
          </a>
          <div class="launch-url">
            <code>{{ APP_URL }}</code>
            <button type="button" class="copy" @click="copy" :aria-label="copied ? 'Address copied' : 'Copy the workspace address'">
              {{ copied ? 'COPIED' : 'COPY' }}
            </button>
          </div>
          <dl class="launch-facts">
            <template v-for="f in runtimes" :key="f.k">
              <dt>{{ f.k }}</dt>
              <dd>{{ f.v }}</dd>
            </template>
          </dl>
          <p class="launch-share">
            On a phone right now?
            <button type="button" class="copy inline" @click="share">{{ shared ? 'SENT' : 'SHARE THIS PAGE' }}</button>
          </p>
          <p class="launch-note">
            GitHub is the only sign-in. Mosh asks for your identity, never your repositories — no
            repo scope, no code scope, no email scope is requested.
          </p>
        </div>

        <ol class="paths reveal">
          <li v-for="o in outcomes" :key="o.id" class="path">
            <div class="path-top">
              <span class="path-tag">{{ o.tag }}</span>
              <h3>{{ o.title }}</h3>
            </div>
            <p>{{ o.body }}</p>
            <a class="path-link" :href="tryMoshUrl(o.id)">Start with {{ o.tag.toLowerCase() }} ↗</a>
          </li>
        </ol>
      </div>
    </div>
  </section>
</template>

<style scoped>
.hl { color: var(--accent); }
.try { border-top: 1px solid var(--border); }
.try-grid {
  display: grid;
  grid-template-columns: 0.9fr 1.1fr;
  gap: 26px;
  align-items: start;
}
.launch {
  border: 1px solid var(--border-strong);
  background: var(--surface);
  padding: 26px;
  position: relative;
  overflow: hidden;
}
/* A slow sweep across the top edge: the panel is a live thing, not a screenshot. */
.launch::before {
  content: '';
  position: absolute;
  top: 0;
  left: -40%;
  width: 40%;
  height: 1px;
  background: linear-gradient(90deg, transparent, var(--accent), transparent);
  animation: sweep 6s ease-in-out infinite;
}
@keyframes sweep {
  0%, 100% { left: -40%; }
  50% { left: 100%; }
}
.launch-head { display: flex; align-items: center; gap: 9px; }
.pulse {
  width: 7px;
  height: 7px;
  background: var(--accent);
  box-shadow: 0 0 0 0 var(--accent-dim);
  animation: pulse 2.4s ease-out infinite;
}
@keyframes pulse {
  0% { box-shadow: 0 0 0 0 var(--accent-dim); }
  70% { box-shadow: 0 0 0 9px transparent; }
  100% { box-shadow: 0 0 0 0 transparent; }
}
.launch-state {
  font-family: var(--font-mono);
  font-size: 0.66rem;
  letter-spacing: 0.16em;
  color: var(--accent);
}
.launch-title {
  font-family: var(--font-mono);
  font-size: 1.24rem;
  margin: 16px 0 18px;
  color: var(--text);
}
.launch-cta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 15px 18px;
  background: var(--accent);
  color: #0a0e17;
  font-family: var(--font-mono);
  font-weight: 700;
  letter-spacing: 0.06em;
  font-size: 0.95rem;
  transition: box-shadow 0.2s ease, transform 0.2s ease;
}
.launch-cta:hover {
  box-shadow: 0 0 0 4px var(--accent-dim);
  transform: translateY(-1px);
}
.launch-url {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 14px;
  border: 1px solid var(--border);
  padding: 8px 10px;
  min-width: 0;
}
.launch-url code {
  font-family: var(--font-mono);
  font-size: 0.72rem;
  color: var(--muted);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
  min-width: 0;
}
.copy {
  flex: none;
  background: transparent;
  border: 1px solid var(--border-strong);
  color: var(--text);
  font-family: var(--font-mono);
  font-size: 0.64rem;
  letter-spacing: 0.08em;
  padding: 4px 8px;
  cursor: pointer;
}
.copy:hover { border-color: var(--accent); color: var(--accent); }
.launch-facts {
  display: grid;
  grid-template-columns: auto 1fr auto 1fr;
  gap: 8px 10px;
  margin-top: 20px;
  font-family: var(--font-mono);
  font-size: 0.7rem;
}
.launch-facts dt { color: var(--faint); letter-spacing: 0.08em; text-transform: uppercase; }
.launch-facts dd { color: var(--text); }
.launch-share {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-top: 12px;
  font-size: 0.74rem;
  color: var(--faint);
}
.copy.inline { padding: 3px 7px; }
.launch-note {
  margin-top: 18px;
  font-size: 0.82rem;
  color: var(--muted);
  line-height: 1.6;
}
.paths { list-style: none; display: flex; flex-direction: column; }
.path {
  padding: 20px 0;
  border-top: 1px solid var(--border);
  display: grid;
  gap: 8px;
}
.path:last-child { border-bottom: 1px solid var(--border); }
.path-top { display: flex; align-items: baseline; gap: 12px; flex-wrap: wrap; }
.path-tag {
  font-family: var(--font-mono);
  font-size: 0.62rem;
  letter-spacing: 0.14em;
  color: var(--accent);
  border: 1px solid var(--border-strong);
  padding: 2px 7px;
}
.path h3 {
  font-family: var(--font-mono);
  font-size: 1.02rem;
  font-weight: 600;
  color: var(--text);
}
.path p { color: var(--muted); font-size: 0.94rem; }
.path-link {
  font-family: var(--font-mono);
  font-size: 0.74rem;
  letter-spacing: 0.06em;
  color: var(--accent);
}
.path-link:hover { text-decoration: underline; text-underline-offset: 3px; }

@media (max-width: 900px) {
  .try-grid { grid-template-columns: 1fr; gap: 20px; }
  .launch { padding: 20px; }
  .launch-facts { grid-template-columns: auto 1fr auto 1fr; }
}
</style>
