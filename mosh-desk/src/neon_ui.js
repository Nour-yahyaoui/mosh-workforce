// Embedded by Rust after the workspace script. Secrets/capabilities stay in this
// tab's memory; no localStorage, chat message, model prompt or artifact gets a DSN.
let NEON = { purpose: null, run: null, capability: null, busy: false };
const neonDialog = $('neon-dialog');
function openNeonAgent() { renderNeonAgent(); neonDialog.showModal(); }
window.openNeonAgent = openNeonAgent;
document.querySelectorAll('[data-neon-open]').forEach((button) => button.addEventListener('click', openNeonAgent));
$('neon-close').addEventListener('click', () => neonDialog.close());
document.querySelectorAll('[data-neon-purpose]').forEach((button) => button.addEventListener('click', () => {
  NEON.purpose = button.dataset.neonPurpose;
  renderNeonAgent();
  $('neon-connection').focus();
}));
$('neon-back').addEventListener('click', () => { NEON.purpose = null; renderNeonAgent(); });
function renderNeonAgent() {
  const run = NEON.run;
  const contextTitle = run?.context_title || STATE.chats.find((chat) => chat.id === STATE.activeChatId)?.title || 'New conversation';
  $('neon-context-label').textContent = 'Context: ' + contextTitle + (run && run.chat_id !== STATE.activeChatId ? ' · This session uses its original chat. Disconnect to choose another.' : ' · Only this chat’s memory and skills are used.');
  const phase = run?.phase || (NEON.purpose ? 'connection' : 'purpose');
  const finished = ['committed', 'verification_required'].includes(phase);
  $('neon-purpose-stage').hidden = phase !== 'purpose';
  $('neon-connection-stage').hidden = phase !== 'connection';
  $('neon-work-stage').hidden = !run;
  $('neon-disconnect').hidden = !run || finished;
  $('neon-purpose-label').textContent = run?.purpose || NEON.purpose || 'Not selected';
  $('neon-notice').textContent = run?.error || '';
  $('neon-notice').hidden = !run?.error;
  $('neon-progress').hidden = !NEON.busy;
  const phases = ['purpose', 'connection', 'connected', 'ready', 'committed'];
  const step = phase === 'planning' || phase === 'blocked' ? 2 : phase === 'executing' || phase === 'verification_required' ? 3 : phases.indexOf(phase);
  document.querySelectorAll('[data-neon-step]').forEach((item, index) => {
    item.classList.toggle('current', index === step);
    item.classList.toggle('complete', index < step);
    if (index === step) item.setAttribute('aria-current', 'step'); else item.removeAttribute('aria-current');
  });
  if (run) {
    $('neon-target').textContent = `${run.database} · ${run.host}`;
    $('neon-namespace').textContent = run.namespace;
    $('neon-summary').textContent = run.summary || 'Connected with verified access. No schema changes have been made.';
    $('neon-assumptions').replaceChildren(...(run.assumptions || []).map((text) => { const item = document.createElement('li'); item.textContent = text; return item; }));
    $('neon-reviews').innerHTML = (run.reviews || []).map((review, index) => `<section class="neon-review"><h3>Mosh review · Round ${index + 1} <span class="tag">${review.approved && !review.changes.length ? 'Approved design' : 'Revision needed'}</span></h3><div class="neon-review-grid">${[['Good', review.good], ['Risks & trade-offs', review.risks], ['Required changes', review.changes]].map(([title, items]) => `<div><h4>${title}</h4><ul>${items.length ? items.map((text) => `<li>${esc(text)}</li>`).join('') : '<li>None reported</li>'}</ul></div>`).join('')}</div></section>`).join('');
    const sql = run.sql || '';
    if ($('neon-sql').dataset.hash !== run.hash || $('neon-sql').dataset.phase !== phase) {
      $('neon-sql').innerHTML = sql ? renderMarkdown('```sql\n' + sql + '\n```') : '';
      $('neon-sql').dataset.hash = run.hash || '';
      $('neon-sql').dataset.phase = phase;
    }
    $('neon-sql-section').hidden = !sql;
    $('neon-sql-label').textContent = phase === 'committed' ? 'Exact SQL executed' : phase === 'verification_required' ? 'SQL attempted — verify the database' : 'Exact SQL proposed · nothing executed yet';
    $('neon-approval').hidden = phase !== 'ready';
    $('neon-confirmation-text').textContent = `CREATE ${run.namespace}`;
    $('neon-production-row').hidden = run.purpose !== 'production';
    $('neon-plan').hidden = !['connected', 'ready', 'blocked'].includes(phase);
    $('neon-plan').textContent = phase === 'connected' ? 'Draft schema & ask Mosh to review' : 'Revise plan & review again';
    $('neon-result').hidden = !finished;
    $('neon-result').textContent = phase === 'committed'
      ? 'Schema created successfully. Your chat now contains the summary and exact executed SQL. Database access is disconnected.'
      : 'Execution outcome needs verification. Do not retry until you inspect the database. This approval cannot be reused.';
    $('neon-new').hidden = !finished;
  }
  neonDialog.querySelectorAll('button:not(#neon-close)').forEach((button) => { button.disabled = NEON.busy; });
  $('neon-connection').disabled = NEON.busy;
  $('neon-execute').disabled = NEON.busy || phase !== 'ready' || $('neon-confirmation').value !== `CREATE ${run?.namespace}` || !$('neon-execution-approval').checked || (run?.purpose === 'production' && !$('neon-production-ack').checked);
}
async function neonRequest(action, payload) {
  const response = await fetch('/api/desk/neon/' + action, { method: 'POST', headers: { 'Content-Type': 'application/json', 'X-Mosh-Neon-Intent': 'user-granted' }, body: JSON.stringify(payload) });
  const data = await response.json();
  if (!response.ok) throw new Error(data.error || 'Neon request failed');
  return data;
}
async function neonWork(label, work) {
  NEON.busy = true;
  $('neon-progress').textContent = label;
  $('neon-local-error').textContent = '';
  renderNeonAgent();
  try { await work(); }
  catch (error) { $('neon-local-error').textContent = error.message || 'Could not complete this step. Nothing will be retried automatically.'; }
  finally { NEON.busy = false; renderNeonAgent(); }
}
$('neon-plug').addEventListener('click', () => neonWork('Connecting securely · inspecting schema metadata only…', async () => {
  if (!NEON.purpose) throw new Error('Choose testing, development or production first.');
  if (!$('neon-access-consent').checked) throw new Error('Confirm database access before plugging in.');
  const connection = $('neon-connection').value.trim();
  $('neon-connection').value = '';
  if (!connection) throw new Error('Enter your Neon connection string.');
  if (!STATE.activeChatId) await createNewChat();
  const data = await neonRequest('grant', { chat_id: STATE.activeChatId, purpose: NEON.purpose, connection_string: connection, access_granted: true });
  NEON.run = data.run;
  NEON.capability = data.capability;
}));
$('neon-plan').addEventListener('click', () => neonWork('Planner drafts → Mosh critiques → revisions · up to 3 rounds. No SQL is being executed.', async () => {
  $('neon-confirmation').value = '';
  $('neon-execution-approval').checked = false;
  $('neon-production-ack').checked = false;
  const data = await neonRequest('plan', { id: NEON.run.id, capability: NEON.capability, requirements: $('neon-requirements').value });
  NEON.run = data.run;
}));
$('neon-execute').addEventListener('click', () => neonWork('Executing your approved SQL in a bounded transaction…', async () => {
  // Never leave a reusable approval button after an ambiguous transport failure.
  try {
    const data = await neonRequest('execute', { id: NEON.run.id, capability: NEON.capability, hash: NEON.run.hash,
      confirmation: $('neon-confirmation').value, execution_approved: $('neon-execution-approval').checked, production_ack: $('neon-production-ack').checked });
    NEON.run = data.run;
    NEON.capability = null;
    await fetchDeskState().catch(() => notify('Database result saved. Reload chat history to see the audit summary.'));
  } catch (error) {
    NEON.run.phase = 'verification_required';
    NEON.run.error = 'Execution could not be confirmed. Verify the database before starting another run; no automatic retry will occur.';
    throw error;
  }
}));
$('neon-disconnect').addEventListener('click', () => neonWork('Revoking database access…', async () => {
  await neonRequest('revoke', { id: NEON.run.id, capability: NEON.capability });
  NEON = { purpose: null, run: null, capability: null, busy: true };
  $('neon-access-consent').checked = false;
  notify('Neon access revoked. No SQL was executed by disconnecting.');
}));
$('neon-new').addEventListener('click', () => {
  NEON = { purpose: null, run: null, capability: null, busy: false };
  $('neon-access-consent').checked = false;
  $('neon-requirements').value = '';
  renderNeonAgent();
});
['neon-confirmation', 'neon-execution-approval', 'neon-production-ack'].forEach((id) => $(id).addEventListener('input', renderNeonAgent));
$('neon-sql').addEventListener('click', (event) => {
  const button = event.target.closest('[data-copy-code]');
  if (button) copyChatContent(button, button.closest('.code-block').querySelector('code').textContent);
});
// Escape/close does not pretend to revoke a live connection or cancel a commit.
neonDialog.addEventListener('close', () => { $('neon-connection').value = ''; if (NEON.capability) notify('Neon session remains available in this tab. Reopen the agent to disconnect; access expires within 30 minutes.'); });
