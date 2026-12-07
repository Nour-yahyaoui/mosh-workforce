// Manual bridge only. Pairing credentials are transient and never saved in chat/storage.
let WALL = { session: null, bundle: null, busy: false, timer: null, epoch: 0 };
async function wallApi(action, body = {}) {
  const response = await fetch('/api/desk/wall/' + action, { method: 'POST', headers: { 'Content-Type': 'application/json', 'X-Mosh-Wall-Intent': 'user-granted' }, body: JSON.stringify(body) });
  const data = await response.json();
  if (!response.ok) throw new Error(data.error || 'Wall request failed');
  return data;
}
function renderWall() {
  const paired = !!WALL.session?.session_id;
  const pending = !!WALL.session?.pending;
  $('wall-status').textContent = WALL.session?.status || 'Not paired';
  $('wall-pair-stage').hidden = paired;
  $('wall-send-stage').hidden = !paired || WALL.session?.chat_id !== STATE.activeChatId || WALL.session?.expired;
  $('wall-bundle-stage').hidden = !WALL.bundle;
  $('wall-revoke').hidden = !paired;
  $('wall-dialog').querySelectorAll('button:not(#wall-close)').forEach((button) => { button.disabled = WALL.busy; });
  $('wall-send').disabled = WALL.busy || pending;
  if (paired && WALL.session.chat_id !== STATE.activeChatId) $('wall-status').textContent += ' · Paired to another chat. Return to that chat, or revoke before pairing here.';
}
async function wallWork(work) {
  if (WALL.busy) return;
  WALL.busy = true; $('wall-error').textContent = ''; renderWall();
  try { await work(); } catch (error) { $('wall-error').textContent = error.message; }
  finally { WALL.busy = false; renderWall(); }
}
function wallPoll() {
  clearTimeout(WALL.timer);
  if (!WALL.session?.pending) return;
  WALL.timer = setTimeout(async () => {
    try {
      WALL.session = await wallApi('status');
      await fetchDeskState();
      renderWall();
      wallPoll();
    } catch (error) { $('wall-error').textContent = 'Wall status unavailable. Reopen to check again. ' + error.message; }
  }, 3000);
}
async function openWall() {
  $('wall-dialog').showModal();
  $('wall-dialog').scrollTop = 0;
  $('wall-prompt').value = $('chat-input').value === '/start-wall' ? '' : $('chat-input').value;
  await wallWork(async () => { WALL.session = await wallApi('status'); wallPoll(); });
}
$('wall-open').addEventListener('click', openWall);
$('wall-close').addEventListener('click', () => $('wall-dialog').close());
function clearWallSecrets() { WALL.epoch++; WALL.bundle = null; $('wall-context').value = ''; $('wall-share').checked = false; renderWall(); }
$('wall-dialog').addEventListener('close', clearWallSecrets);
$('wall-dialog').addEventListener('cancel', clearWallSecrets);
$('wall-pair').addEventListener('click', () => wallWork(async () => {
  if (!$('wall-consent').checked) throw new Error('Approve pairing first. No prompt will be sent yet.');
  if (!STATE.activeChatId) await createNewChat();
  const epoch = WALL.epoch;
  const data = await wallApi('start', { chat_id: STATE.activeChatId, consent: true });
  if (epoch === WALL.epoch && $('wall-dialog').open) WALL.bundle = { base_url: data.base_url, session_id: data.session_id, worker_token: data.worker_token };
  WALL.session = await wallApi('status');
}));
$('wall-preview').addEventListener('click', () => wallWork(async () => {
  const epoch = WALL.epoch;
  const data = await wallApi('preview', { chat_id: STATE.activeChatId, skill_ids: STATE.pendingSkills.map((skill) => skill.id) });
  if (epoch !== WALL.epoch || !$('wall-dialog').open) return;
  $('wall-context').value = data.context;
  $('wall-share').checked = false;
}));
$('wall-send').addEventListener('click', () => wallWork(async () => {
  const message = $('wall-prompt').value.trim();
  if (!message) throw new Error('Describe the problem first.');
  await wallApi('send', { chat_id: STATE.activeChatId, message, context: $('wall-share').checked ? $('wall-context').value : '' });
  if ($('chat-input').value.trim() === message) { $('chat-input').value = ''; resizeChatInput(); }
  $('wall-prompt').value = ''; $('wall-context').value = ''; $('wall-share').checked = false;
  WALL.session = await wallApi('status');
  await fetchDeskState(); wallPoll();
}));
$('wall-revoke').addEventListener('click', () => wallWork(async () => {
  await wallApi('revoke'); WALL.session = null; WALL.bundle = null; clearTimeout(WALL.timer);
  $('wall-consent').checked = false; $('wall-context').value = ''; $('wall-share').checked = false;
  await fetchDeskState();
}));
$('wall-download').addEventListener('click', () => {
  if (!WALL.bundle) return;
  const url = URL.createObjectURL(new Blob([JSON.stringify(WALL.bundle, null, 2)], { type: 'application/json' }));
  const anchor = document.createElement('a'); anchor.href = url; anchor.download = 'mosh-wall-private.json'; anchor.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
});
