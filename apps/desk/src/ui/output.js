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
function artifactChips(artifacts, runId) {
  if (!artifacts || !artifacts.length) return '';
  const items = artifacts.map((file) => {
    const name = String(file.name || '').split('/').pop() || 'file';
    const previewable = file.lang === 'html';
    return `<li>
      <span class="artifact-name">${ICONS['file-text'] || ''}${esc(name)}</span>
      <span class="artifact-actions">
        ${previewable ? `<button type="button" class="artifact-btn" data-preview-run="${attr(runId)}" data-preview-file="${attr(file.name)}">Preview</button>` : ''}
        <button type="button" class="artifact-btn" data-open-file="workspace:${attr(file.name)}">Open</button>
      </span>
    </li>`;
  });
  return `<div class="artifacts">
    <div class="artifacts-title">${artifacts.length === 1 ? 'File' : `${artifacts.length} files`}</div>
    <ul class="artifact-list">${items.join('')}</ul>
  </div>`;
}

/// The number of steps that ran, and what produced them — one line, closed by default.
///
/// `summary` is a short log of what the run did; when it is missing the line still reports the
/// count, because the count is the honest part.
function traceDetails(run) {
  const agents = run.agents || [];
  if (!agents.length) return '';
  const failed = agents.filter((agent) => agent.status === 'error').length;
  const running = agents.filter((agent) => agent.status === 'running').length;
  const n = agents.length;
  const steps = `${n} ${n === 1 ? 'step' : 'steps'}`;
  const label = running
    ? `${steps} · ${running} running`
    : failed
      ? `${steps} · ${failed} failed`
      : steps;
  const rows = agents
    .map((agent) => {
      const mark = agent.status === 'done' ? 'ok' : agent.status === 'error' ? 'error' : agent.status === 'running' ? 'run' : 'wait';
      return `<details class="trace-step trace-${mark}">
        <summary><span class="trace-dot" aria-hidden="true"></span>${esc(agent.name || agent.id)}<span class="trace-role">${esc(agent.role || '')}</span></summary>
        <div class="trace-output">${agent.output ? renderMarkdown(agent.output) : '<p class="hint">No output yet.</p>'}</div>
      </details>`;
    })
    .join('');
  const answered = typeof run.answered_agents === 'number' ? run.answered_agents : null;
  const status = run.stage === 'ready' && answered === 0 ? 'not run' : (run.stage || '');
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
    ? '<div class="run-state run-error">Something failed. The steps below show where.</div>'
    : run.stage === 'cancelled'
      ? '<div class="run-state">Stopped.</div>'
      : '';
  return `<div class="run" id="run-${esc(run.id)}">
    ${body ? renderMarkdown(body) : '<p class="hint">Working…</p>'}
    ${state}
    ${artifactChips(run.artifacts, run.id)}
    ${needsDecision ? decisionBar(msg, run) : ''}
    ${traceDetails(run)}
  </div>`;
}

/// A run that genuinely needs the person's permission — one sentence and two buttons.
function decisionBar(msg, run) {
  const chatId = msg.chatId || STATE.activeChatId;
  const count = (run.missing_agents || []).length;
  const what = count
    ? `${count} agent${count === 1 ? '' : 's'} needed for this run ${count === 1 ? 'is' : 'are'} not installed locally.`
    : 'This run needs your permission before it spends a heavy request.';
  const label = count ? 'Download and run' : 'Run it';
  return `<div class="decision">
    <p>${esc(what)}</p>
    <div class="decision-actions">
      <button type="button" class="btn-primary" data-approve-run="${attr(chatId)}" data-run-id="${attr(run.id)}">${esc(label)}</button>
      <button type="button" class="btn-quiet" data-cancel-run="${attr(chatId)}" data-run-id="${attr(run.id)}">Cancel</button>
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
  document.querySelector('.chat-main')?.classList.add('preview-open');
  PREVIEW.open = true;
  PREVIEW.file = fileKey;
  const response = await fetch('/api/desk/local-file?key=' + encodeURIComponent(fileKey));
  if (!response.ok) {
    el.frame.hidden = true;
    el.empty.hidden = false;
    el.empty.textContent = 'This file could not be read. It may have been deleted.';
    return;
  }
  const data = await response.json();
  const content = data.content || '';
  if (/\.html?$/i.test(name) || /\.html?$/i.test(fileKey)) {
    el.frame.hidden = false;
    el.empty.hidden = true;
    el.frame.srcdoc = content;
  } else {
    el.frame.hidden = true;
    el.empty.hidden = false;
    el.empty.innerHTML = `<pre class="preview-code"><code>${esc(content)}</code></pre>`;
  }
}

function closePreview() {
  const el = previewElements();
  PREVIEW.open = false;
  PREVIEW.file = null;
  if (!el.panel) return;
  el.panel.hidden = true;
  if (el.frame) el.frame.srcdoc = '';
  setPreviewWide(false);
  document.querySelector('.chat-main')?.classList.remove('preview-open');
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
  button.setAttribute('aria-label', wide ? 'Restore preview' : 'Expand preview');
  button.title = wide ? 'Restore' : 'Expand';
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

document.addEventListener('keydown', (event) => {
  if (event.key === 'Escape' && PREVIEW.open) closePreview();
});
