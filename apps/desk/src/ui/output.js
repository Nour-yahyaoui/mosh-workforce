// ---- Output surface: artifacts, trace, preview -----------------------------
// Three rules for everything in this file:
//
//  1. **The work, not the cast.** What a person wants to know is what is being done and what
//     came out of it. An agent list, a topology diagram and a permission banner are machinery;
//     they live behind one quiet line that says how many steps ran, closed by default.
//  2. **A reply is a document, not a bubble.** Assistant turns get typographic headings,
//     lists, quotes, tables and code with a header; a bubble is for what the person said.
//  3. **A produced file opens where it is.** A page previews in a real panel beside the
//     conversation, at a size that can be read, and can take the whole window.

const PREVIEW = { open: false, file: null, artifacts: [] };

/// Every string in the output surface goes through the catalogue. `app.js` owns the reader and
/// the chosen language; this is the same lookup with a placeholder pass, so a translation that
/// moves `{n}` to another position still works.
function runText(key, vars) {
  const raw = typeof uiText === 'function' ? uiText(key) : key;
  if (!vars) return raw;
  return Object.entries(vars).reduce(
    (text, [name, value]) => text.replaceAll(`{${name}}`, String(value)),
    raw,
  );
}

/// One escaped attribute value, safe inside a `data-` attribute quoted with ".
function attr(value) {
  return esc(String(value ?? '')).replace(/"/g, '&quot;');
}

/// The language label for a code fence, shown in the code header.
function fenceLabel(language) {
  const map = {
    js: 'JavaScript', javascript: 'JavaScript', ts: 'TypeScript', typescript: 'TypeScript',
    jsx: 'JSX', tsx: 'TSX', css: 'CSS', html: 'HTML', json: 'JSON', rust: 'Rust', rs: 'Rust',
    py: 'Python', python: 'Python', bash: 'Shell', sh: 'Shell', sql: 'SQL', md: 'Markdown',
    diff: 'Diff', toml: 'TOML', yaml: 'YAML', yml: 'YAML',
  };
  const key = String(language || '').toLowerCase();
  return map[key] || (key ? key.toUpperCase() : 'Code');
}

/// Files a run produced, as a list a person can act on.
///
/// A produced app is usually a page and the two files it needs. The page gets the green button
/// because a page is the thing that runs; the stylesheet and script get a quiet row, because
/// pressing "run" on a stylesheet is not a thing anyone wants to do.
function artifactChips(artifacts, runId) {
  if (!artifacts || !artifacts.length) return '';
  const items = artifacts.map((file) => {
    const name = String(file.name || '').split('/').pop() || 'file';
    const previewable = file.lang === 'html';
    const size = typeof file.size === 'number' ? formatBytes(file.size) : '';
    return `<li class="artifact-row">
      <span class="artifact-icon lang-${attr(file.lang)}">${ICONS['file-text'] || ''}</span>
      <button type="button" class="artifact-name" data-open-file="workspace:${attr(file.name)}">
        ${esc(name)}${size ? `<span class="artifact-size">${esc(size)}</span>` : ''}
      </button>
      ${previewable
        ? `<button type="button" class="artifact-run" data-preview-run="${attr(runId)}" data-preview-file="${attr(file.name)}">${ICONS['play'] || ''}<span>Preview</span></button>`
        : `<span class="artifact-actions"><button type="button" class="artifact-btn" data-open-file="workspace:${attr(file.name)}">${esc(runText('preview.open'))}</button></span>`}
    </li>`;
  });
  return `<div class="artifacts">
    <div class="artifacts-title">${esc(runText(artifacts.length === 1 ? 'files.one' : 'files.many', { n: artifacts.length }))}</div>
    <ul class="artifact-list">${items.join('')}</ul>
  </div>`;
}

/// Bytes as a person reads them. A page is 8 KB, not 8192 B.
function formatBytes(size) {
  if (!Number.isFinite(size) || size < 0) return '';
  if (size < 1024) return `${size} B`;
  if (size < 1024 * 1024) return `${(size / 1024).toFixed(size < 10240 ? 1 : 0)} KB`;
  return `${(size / (1024 * 1024)).toFixed(1)} MB`;
}

/// The steps that ran, folded into one line a person can ignore.
///
/// The old card showed every mechanic name of every agent while the run was still going, which is
/// a machine describing itself. What is useful afterwards is: how many steps, what each did, and
/// whether any failed — so the line says the count and the details are one click away.
function traceDetails(run) {
  const agents = run.agents || [];
  if (!agents.length) return '';
  const failed = agents.filter((agent) => agent.status === 'error').length;
  const running = agents.filter((agent) => agent.status === 'running').length;
  const skipped = agents.filter((agent) => agent.status === 'skipped').length;
  const n = agents.length;
  const steps = runText(n === 1 ? 'run.step_one' : 'run.step_many', { n });
  const label = running
    ? runText('run.steps_running', { steps, n: running })
    : failed
      ? runText('run.steps_failed', { steps, n: failed })
      : skipped && skipped === n
        ? runText('run.status_not_run')
        : steps;
  const rows = agents
    .map((agent) => {
      const mark = agent.status === 'done' ? 'ok' : agent.status === 'error' ? 'error' : agent.status === 'running' ? 'run' : 'wait';
      const name = esc(agent.name || agent.id);
      // The agent's own words, when it has any. A step that produced nothing says so quietly
      // instead of showing an empty box.
      const body = agent.output
        ? renderMarkdown(agent.output)
        : `<p class="hint">${esc(runText(agent.status === 'skipped' ? 'run.skipped' : 'run.no_output_yet'))}</p>`;
      return `<details class="trace-step trace-${mark}">
        <summary><span class="trace-dot" aria-hidden="true"></span><span class="trace-name">${name}</span><span class="trace-role">${esc(agent.role || '')}</span></summary>
        <div class="trace-output">${body}</div>
      </details>`;
    })
    .join('');
  const answered = typeof run.answered_agents === 'number' ? run.answered_agents : null;
  // Say the stage in a word instead of the machine's own vocabulary (`merging`, `proposal`).
  const stageKey = {
    proposal: 'run.status_working', downloading: 'run.status_working', running: 'run.status_working',
    merging: 'run.status_working', ready: 'run.status_done', cancelled: 'run.status_stopped',
    error: 'run.status_failed',
  }[run.stage];
  const status = run.stage === 'ready' && answered === 0
    ? runText('run.status_not_run')
    : stageKey ? runText(stageKey) : '';
  return `<details class="trace">
    <summary><span class="trace-caret" aria-hidden="true"></span>${esc(label)}<span class="trace-when">${esc(status)}</span></summary>
    <div class="trace-body">${rows}</div>
  </details>`;
}

/// One assistant turn: the document, then what it produced, then how it got there.
///
/// This replaces the orchestration card. There is no stage badge, no gateway URL, no SVG
/// topology and no "Permit Download & Run": a run that needs a decision asks for it in words in
/// the reply itself, and a run that is finished says so by being finished.
function renderRun(msg, run) {
  const ready = run.stage === 'ready';
  const blocked = run.stage === 'proposal';
  const needsDecision = run.needs_download_permission || blocked;
  const body = ready && run.merged_summary
    ? run.merged_summary
    : (run.agents || []).map((agent) => agent.output || '').filter(Boolean).join('\n\n');
  const state = run.stage === 'error'
    ? `<div class="run-state run-error">${esc(runText('run.failed'))}</div>`
    : run.stage === 'cancelled'
      ? `<div class="run-state">${esc(runText('run.stopped'))}</div>`
      : '';
  return `<div class="run" id="run-${esc(run.id)}">
    ${body ? renderMarkdown(body) : `<p class="hint">${esc(runText('run.working'))}</p>`}
    ${state}
    ${artifactChips(run.artifacts, run.id)}
    ${needsDecision ? decisionBar(msg, run) : ''}
    ${traceDetails(run)}
  </div>`;
}

/// A run that genuinely needs the person's agreement — said as three things, in order:
/// what will be downloaded, where it goes, and what will happen after. The old bar said "download
/// and run 3 agents", which is a sentence about our architecture; this is a sentence about the
/// person's machine.
///
/// Two buttons, and the safe one is the default: nothing leaves this step without a press, and
/// "Not now" costs nothing.
function decisionBar(msg, run) {
  const chatId = msg.chatId || STATE.activeChatId;
  const missing = run.missing_agents || [];
  const count = missing.length;
  const names = missing.slice(0, 3).map((id) => `<code>${esc(id)}</code>`).join(', ')
    + (count > 3 ? ` +${count - 3}` : '');
  const rows = count
    ? `<p>${esc(runText(count === 1 ? 'decision.ask_one' : 'decision.ask_many', { n: count })).replace('{agents}', names)}</p>
       <ul class="decision-facts">
         <li>${ICONS['download'] || ''}<span>${esc(runText('decision.fact_download'))}</span></li>
         <li>${ICONS['folder'] || ''}<span>${esc(runText('decision.fact_folder'))}</span></li>
         <li>${ICONS['shield'] || ''}<span>${esc(runText('decision.fact_nothing'))}</span></li>
       </ul>`
    : `<p>${esc(runText('decision.heavy'))}</p>`;
  const label = runText(count ? 'decision.download_run' : 'decision.run');
  return `<div class="decision" role="group" aria-label="${attr(label)}">
    ${rows}
    <div class="decision-actions">
      <button type="button" class="btn-primary" data-approve-run="${attr(chatId)}" data-run-id="${attr(run.id)}">${esc(label)}</button>
      <button type="button" class="btn-quiet" data-cancel-run="${attr(chatId)}" data-run-id="${attr(run.id)}">${esc(runText('decision.cancel'))}</button>
    </div>
  </div>`;
}

// ---- Preview panel -------------------------------------------------------

function previewElements() {
  return {
    panel: $('preview-panel'),
    body: $('preview-body'),
    title: $('preview-title'),
    meta: $('preview-meta'),
    frame: $('preview-frame'),
    empty: $('preview-empty'),
    notice: $('preview-notice'),
  };
}

/// Open a workspace file in the panel. Fetches once per open; the frame is the only place a
/// produced page runs, and it runs with scripts but without the desk's origin.
async function openPreview(fileKey, label) {
  const el = previewElements();
  if (!el.panel) return;
  const name = label || String(fileKey).split('/').pop();
  el.title.textContent = name;
  el.meta.textContent = fileKey;
  el.panel.hidden = false;
  const grip = $('preview-resizer');
  if (grip) grip.hidden = false;
  applyPreviewWidth();
  document.querySelector('.chat-main')?.classList.add('preview-open');
  PREVIEW.open = true;
  PREVIEW.file = fileKey;
  reflectPreviewTab(true, name);
  if (el.notice) { el.notice.hidden = true; el.notice.textContent = ''; }
  const response = await fetch('/api/desk/local-file?key=' + encodeURIComponent(fileKey));
  if (!response.ok) {
    el.frame.hidden = true;
    el.empty.hidden = false;
    el.empty.textContent = runText('preview.unreadable');
    return;
  }
  const data = await response.json();
  const content = data.content || '';
  // Say what the policy is about to refuse, before the frame renders a page with holes in it. Only
  // for a real page: a stylesheet or JSON shown as text has no images to lose.
  if (el.notice) {
    const problems = previewProblems(content);
    const text = /^\s*<(!doctype|html)/i.test(content) ? previewProblemText(problems) : '';
    el.notice.textContent = text;
    el.notice.hidden = !text;
  }
  // A page is opened by URL, never by `srcdoc`. A `srcdoc` document has no base URL, so the
  // page's own `<link href="styles.css">` and `<script src="script.js">` resolve against the
  // desk and 404: the preview renders unstyled and it looks as though the model wrote bad CSS.
  // The route serves those sibling files at their real paths, which is what makes the page work.
  const url = data.preview_url || '';
  if (url && (/\.html?$/i.test(name) || /\.html?$/i.test(fileKey))) {
    el.frame.hidden = false;
    el.empty.hidden = true;
    el.frame.removeAttribute('srcdoc');
    el.frame.src = url;
  } else {
    el.frame.hidden = true;
    el.frame.removeAttribute('src');
    el.empty.hidden = false;
    el.empty.innerHTML = `<pre class="preview-code"><code>${esc(content)}</code></pre>`;
  }
}

/// What the page asked for that the preview will not load, counted from the page's own markup.
///
/// The policy is deliberate (ADR 0010): a preview may load four pinned libraries and nothing else,
/// and images must be `data:` or `blob:` so a page cannot phone home through a pixel. But a blocked
/// element fails silently — the page renders and looks finished — so a model that wrote
/// `<img src="https://...">` produced a broken page nobody could explain. This reads the source and
/// says what was dropped.
///
/// It reads the text rather than the rendered document on purpose: the preview frame is sandboxed
/// without `allow-same-origin`, so the desk genuinely cannot inspect what loaded. Parsing the
/// source with `DOMParser` sees the attributes without fetching anything, which is the same
/// advantage the SVG sanitiser has.
function previewProblems(content) {
  const problems = { images: 0, scripts: 0, styles: 0, fonts: 0 };
  if (!content || !/^\s*<(!doctype|html)/i.test(content)) return problems;
  const doc = new DOMParser().parseFromString(content, 'text/html');
  // A remote image is the common case: it is the one thing a model reaches for that the policy
  // refuses, and the one whose absence is invisible rather than merely broken.
  //
  // "Remote" means an absolute address. `rel.png` and `img/a.png` resolve against the preview's own
  // path and are served, so counting them would warn about a page that renders perfectly — the
  // fastest way to teach a person to ignore this notice.
  const remote = (value) => /^(https?:)?\/\//i.test(String(value || '').trim());
  for (const image of doc.querySelectorAll('img')) {
    const source = String(image.getAttribute('src') || '').trim();
    if (source && remote(source) && !previewPolicyAllows(source)) problems.images += 1;
  }
  // A script or stylesheet on another host. One of the three allowed hosts is exactly as fine as a
  // local file, so the policy is consulted rather than the presence of a scheme.
  for (const script of doc.querySelectorAll('script[src]')) {
    const source = String(script.getAttribute('src') || '').trim();
    if (remote(source) && !previewPolicyAllows(source)) problems.scripts += 1;
  }
  for (const link of doc.querySelectorAll('link[href]')) {
    const rel = String(link.getAttribute('rel') || '').toLowerCase();
    const href = String(link.getAttribute('href') || '').trim();
    if (!rel.includes('stylesheet') || !remote(href) || previewPolicyAllows(href)) continue;
    problems.styles += 1;
  }
  if (doc.querySelector('link[href*="fonts.googleapis"], link[href*="fonts.gstatic"]')) problems.fonts += 1;
  return problems;
}

/// The three hosts the preview policy names. Kept as a literal because the policy is in Rust and
/// the page cannot read it; `preview_policy_tests` keeps the Rust side honest, and this list is why
/// a page that loads Tailwind from the allowed host is not reported as broken.
const PREVIEW_HOSTS = ['https://cdn.tailwindcss.com', 'https://cdn.jsdelivr.net', 'https://unpkg.com'];

function previewPolicyAllows(href) {
  return PREVIEW_HOSTS.some((host) => String(href || '').startsWith(host));
}


/// The sentence a person reads when part of a page was dropped.
function previewProblemText(problems) {
  const parts = [];
  if (problems.images) parts.push(runText(problems.images === 1 ? 'preview.csp_image_one' : 'preview.csp_image_many', { n: problems.images }));
  if (problems.scripts) parts.push(runText('preview.csp_script', { n: problems.scripts }));
  if (problems.styles) parts.push(runText('preview.csp_style', { n: problems.styles }));
  if (problems.fonts) parts.push(runText('preview.csp_font'));
  if (!parts.length) return '';
  return `${parts.join(' ')} ${runText('preview.csp_rule')}`;
}

/// Open the panel on a URL the page already has, rather than a file on disk.
///
/// A drawing has no file, so it arrives as a blob document. Everything else about the panel is the
/// same — the same iframe, the same framing rule — which is what keeps one preview surface honest
/// instead of two that drift.
function openPreviewUrl(url, label) {
  const el = previewElements();
  if (!el.panel || !el.frame) return;
  el.title.textContent = label || runText('diagram.title');
  el.meta.textContent = '';
  el.panel.hidden = false;
  const grip = $('preview-resizer');
  if (grip) grip.hidden = false;
  applyPreviewWidth();
  document.querySelector('.chat-main')?.classList.add('preview-open');
  PREVIEW.open = true;
  PREVIEW.file = null;
  reflectPreviewTab(true, el.title.textContent);
  el.empty.hidden = true;
  if (el.notice) { el.notice.hidden = true; el.notice.textContent = ''; }
  el.frame.hidden = false;
  el.frame.removeAttribute('srcdoc');
  el.frame.src = url;
}

function closePreview() {
  const el = previewElements();
  PREVIEW.open = false;
  PREVIEW.file = null;
  if (!el.panel) return;
  el.panel.hidden = true;
  const grip = $('preview-resizer');
  if (grip) grip.hidden = true;
  if (el.frame) { el.frame.removeAttribute('srcdoc'); el.frame.removeAttribute('src'); }
  if (el.notice) { el.notice.hidden = true; el.notice.textContent = ''; }
  setPreviewWide(false);
  document.querySelector('.chat-main')?.classList.remove('preview-open');
  reflectPreviewTab(false);
}

/// The phone's tab bar is navigation, so it has to show where you are. The preview is a panel
/// rather than a view, which is why it is reflected here instead of in `switchTab`.
function reflectPreviewTab(open, name) {
  const tab = $('mobile-preview-btn');
  if (tab) {
    tab.hidden = !open;
    tab.setAttribute('aria-expanded', open ? 'true' : 'false');
    tab.classList.toggle('active', open);
    if (name) tab.setAttribute('aria-label', 'Preview ' + name);
  }
  const dot = $('mobile-preview-dot');
  if (dot) dot.hidden = true;
}

/// The panel takes the whole window, or gives it back. The button has to say which it will do
/// next — an "expand" arrow on an already-expanded panel is a lie.
function setPreviewWide(wide) {
  const el = previewElements();
  if (!el.panel) return;
  el.panel.classList.toggle('wide', wide);
  const button = $('preview-wide');
  if (!button) return;
  button.setAttribute('aria-pressed', wide ? 'true' : 'false');
  button.setAttribute('aria-label', runText(wide ? 'preview.restore' : 'preview.expand'));
  button.title = runText(wide ? 'preview.restore' : 'preview.expand');
  button.innerHTML = (wide ? ICONS['minimize-2'] : ICONS['maximize-2']) || '';
}

function togglePreviewWide() {
  const el = previewElements();
  if (!el.panel) return;
  setPreviewWide(!el.panel.classList.contains('wide'));
}

// One delegated listener for every control in the output surface. The alternative — an onclick
// attribute per button — is what made the old card impossible to keep safe with a CSP.
document.addEventListener('click', (event) => {
  const target = event.target.closest?.('button');
  if (!target) return;
  if (target.dataset.previewRun !== undefined) {
    openPreview(target.dataset.previewFile, target.dataset.previewFile.split('/').pop());
    return;
  }
  if (target.dataset.openFile) {
    openPreview(target.dataset.openFile, target.dataset.openFile.split('/').pop());
    return;
  }
  if (target.dataset.approveRun) {
    approveRun(target.dataset.approveRun, target.dataset.runId);
    return;
  }
  if (target.dataset.cancelRun) {
    cancelRun(target.dataset.cancelRun, target.dataset.runId);
    return;
  }
  if (target.id === 'preview-close') closePreview();
  if (target.id === 'preview-wide') togglePreviewWide();
});

// ---- A panel a person can size -------------------------------------------
//
// A preview is for looking at an app, and how much room an app needs is not something the desk can
// guess: it depends on the page, the screen and what is being compared beside it. So the split is
// draggable, remembered per device, and keyboard-adjustable — a divider that only responds to a
// mouse is a divider half the people cannot use.
const PREVIEW_WIDTH_KEY = 'mosh-desk-preview-width';
const PREVIEW_MIN = 320;

function previewWidth() {
  const saved = Number(localStorage.getItem(PREVIEW_WIDTH_KEY));
  return Number.isFinite(saved) && saved >= PREVIEW_MIN ? saved : 0;
}

function applyPreviewWidth() {
  const panel = $('preview-panel');
  if (!panel) return;
  const width = previewWidth();
  if (width) panel.style.width = `${width}px`;
  else panel.style.width = '';
}

function setPreviewWidth(px) {
  const panel = $('preview-panel');
  if (!panel || panel.classList.contains('wide')) return;
  const max = Math.max(PREVIEW_MIN, window.innerWidth - 360);
  const width = Math.min(Math.max(Math.round(px), PREVIEW_MIN), max);
  panel.style.width = `${width}px`;
  try { localStorage.setItem(PREVIEW_WIDTH_KEY, String(width)); } catch {}
}

(function wirePreviewResizer() {
  const grip = $('preview-resizer');
  if (!grip) return;
  let dragging = false;
  const onMove = (event) => {
    if (!dragging) return;
    const point = event.touches ? event.touches[0] : event;
    setPreviewWidth(window.innerWidth - point.clientX);
  };
  const stop = () => {
    dragging = false;
    grip.classList.remove('is-dragging');
    document.body.classList.remove('is-resizing');
  };
  grip.addEventListener('pointerdown', (event) => {
    dragging = true;
    grip.classList.add('is-dragging');
    document.body.classList.add('is-resizing');
    grip.setPointerCapture?.(event.pointerId);
    event.preventDefault();
  });
  window.addEventListener('pointermove', onMove);
  window.addEventListener('pointerup', stop);
  window.addEventListener('pointercancel', stop);
  // Arrow keys move the divider; Home restores the default. The step is small enough to aim.
  grip.addEventListener('keydown', (event) => {
    const panel = $('preview-panel');
    if (!panel) return;
    const current = panel.getBoundingClientRect().width;
    const steps = { ArrowLeft: 24, ArrowRight: -24, Home: -Infinity };
    if (!(event.key in steps)) return;
    event.preventDefault();
    setPreviewWidth(event.key === 'Home' ? 0 : current + steps[event.key]);
  });
  window.addEventListener('resize', () => { if (PREVIEW.open) applyPreviewWidth(); });
})();

document.addEventListener('keydown', (event) => {
  if (event.key === 'Escape' && PREVIEW.open) closePreview();
});
