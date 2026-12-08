// Only the DSN lives in a modal. All database work and approvals live in chat.
// Capabilities stay in this tab's memory, never persisted message interactions.
const NEON = new Map();
let neonConnectionTarget = null;
let neonConnectionEpoch = 0;
const neonDialog = $('neon-dialog');
async function neonRequest(action, payload) {
  const response = await fetch('/api/desk/neon/' + action, { method:'POST', headers:{'Content-Type':'application/json','X-Mosh-Neon-Intent':'user-granted'}, body:JSON.stringify(payload) });
  const data = await response.json();
  if (!response.ok) { const error = new Error(data.error || 'Neon request failed'); error.status = response.status; throw error; }
  return data;
}
function renderNeonChatInteraction(message, chat) {
  const i = message.interaction;
  if (!i?.kind?.startsWith('neon-') || i.kind === 'neon-exit') return '';
  const last = [...chat.messages].reverse().find((m) => m.interaction?.kind?.startsWith('neon-'));
  if (last?.id !== message.id) return '';
  const session = NEON.get(chat.id);
  const live = !!session?.capability && (!i.run_id || i.run_id === session.run.id);
  const disabled = STATE.busy ? 'disabled' : '';
  const attrs = `data-neon-chat="${esc(chat.id)}"`;
  if (i.kind === 'neon-purpose') return `<div class="neon-chat-actions">${['testing','development','production'].map((purpose) => `<button type="button" class="btn ghost sm" data-neon-action="purpose" data-purpose="${purpose}" ${attrs} ${disabled}>${purpose[0].toUpperCase()+purpose.slice(1)}</button>`).join('')}</div>`;
  if (!live || i.kind === 'neon-connect') return `<div class="neon-chat-actions"><button type="button" class="btn sm" data-neon-action="connect" data-purpose="${esc(i.purpose || 'development')}" ${attrs} ${disabled}>Connect to Neon privately</button></div>`;
  let approval = '';
  if (i.kind === 'neon-approval' && session.run.phase === 'ready' && session.run.hash === i.hash && session.run.approval_id === i.approval_id) {
    const confirm = `APPLY ${i.hash.slice(0,12)}`;
    approval = `<form class="neon-chat-approval" data-neon-form="execute" ${attrs} data-hash="${esc(i.hash)}" data-approval="${esc(i.approval_id)}"><label>Type <code>${esc(confirm)}</code> to approve this exact draft<input name="confirmation" autocomplete="off" spellcheck="false" required aria-label="Confirm exact SQL" /></label><label class="neon-check"><input type="checkbox" name="execution" required /> I approve executing the SQL shown in this message.</label>${i.purpose === 'production' ? '<label class="neon-check"><input type="checkbox" name="production" required /> I reviewed the production risks and will verify access policies, backups and workload behavior separately.</label>' : ''}<button type="submit" class="btn sm" ${disabled}>Approve &amp; execute this SQL</button></form>`;
  }
  return `${approval}<div class="neon-chat-actions"><button type="button" class="btn ghost sm" data-neon-action="disconnect" ${attrs} ${disabled}>Disconnect database</button></div><details class="neon-row-preview"><summary>Read sample rows (optional)</summary><p class="hint">Share up to five rows from one inspected table with this chat and AI. Review privacy first; arbitrary secrets in rows cannot be detected automatically. This cancels any previous SQL approval.</p><form data-neon-form="inspect" ${attrs}><label>Table to inspect<input name="table" placeholder="public.projects" required aria-label="Table to inspect" /></label><label class="neon-check"><input type="checkbox" name="rows" required /> I permit reading and sharing this bounded row sample.</label><button type="submit" class="btn ghost sm" ${disabled}>Read &amp; share sample</button></form></details>`;
}
async function runNeonPlan(chatId, requirements) {
  const session = NEON.get(chatId);
  if (!session?.capability) { notify('Reconnect privately in this chat before continuing database work.'); return; }
  session.run.phase = 'planning'; session.run.hash = null;
  renderActiveChat();
  const refresh = setInterval(() => fetchDeskState().catch(() => {}), 2500);
  try {
    const data = await neonRequest('plan', {id:session.run.id,capability:session.capability,requirements});
    session.run = data.run;
  } catch (error) { session.run.phase = 'blocked'; throw error; }
  finally { clearInterval(refresh); await fetchDeskState(); }
}
async function neonChatWork(work) {
  if (STATE.busy) return;
  STATE.busy = true; $('send-btn').disabled = true; $('neon-error').textContent = ''; renderActiveChat();
  try { await work(); }
  catch (error) { $('neon-error').textContent = error.message; notify(error.message); }
  finally { STATE.busy = false; $('send-btn').disabled = false; await fetchDeskState().catch(() => {}); renderActiveChat(); }
}
$('messages').addEventListener('click', (event) => {
  const button = event.target.closest('[data-neon-action]');
  if (!button || STATE.busy || button.dataset.neonChat !== STATE.activeChatId) return;
  const chatId = button.dataset.neonChat;
  if (button.dataset.neonAction === 'purpose') { $('chat-input').value = button.dataset.purpose; sendMessage().catch((e) => notify(e.message)); }
  if (button.dataset.neonAction === 'connect') {
    neonConnectionTarget = {chatId,purpose:button.dataset.purpose};
    $('neon-connection').value = ''; $('neon-access-consent').checked = false; $('neon-error').textContent = '';
    neonDialog.showModal(); $('neon-connection').focus();
  }
  if (button.dataset.neonAction === 'disconnect') neonChatWork(async () => {
    const session = NEON.get(chatId);
    await neonRequest('revoke',{id:session.run.id,capability:session.capability}); NEON.delete(chatId);
  });
});
$('messages').addEventListener('submit', (event) => {
  const form = event.target.closest('[data-neon-form]');
  if (!form) return;
  event.preventDefault();
  const chatId = form.dataset.neonChat;
  if (chatId !== STATE.activeChatId || STATE.busy) return;
  const session = NEON.get(chatId);
  if (!session?.capability) return;
  const fields = new FormData(form);
  if (form.dataset.neonForm === 'inspect') neonChatWork(async () => {
    session.run.hash = null;
    await neonRequest('inspect',{id:session.run.id,capability:session.capability,sample_table:String(fields.get('table')),read_rows_approved:fields.get('rows') === 'on'});
    session.run.phase = 'connected';
  });
  if (form.dataset.neonForm === 'execute') neonChatWork(async () => {
    if (session.run.phase !== 'ready' || session.run.hash !== form.dataset.hash) throw new Error('This approval is stale. Ask Mosh for a current draft.');
    try {
      const data = await neonRequest('execute',{id:session.run.id,capability:session.capability,hash:form.dataset.hash,approval_id:form.dataset.approval,confirmation:String(fields.get('confirmation')),execution_approved:fields.get('execution') === 'on',production_ack:fields.get('production') === 'on'});
      session.run = data.run; session.capability = null;
    } catch (error) {
      session.run.phase = error.status ? 'blocked' : 'verification_required';
      throw error;
    }
  });
});
$('neon-plug').addEventListener('click', () => neonChatWork(async () => {
  const target = neonConnectionTarget;
  if (!target || !$('neon-access-consent').checked) throw new Error('Approve connection and schema inspection first.');
  const connection = $('neon-connection').value.trim(); $('neon-connection').value = '';
  if (!connection) throw new Error('Enter the connection string in this private input.');
  const epoch = neonConnectionEpoch;
  $('neon-plug').disabled = true;
  try {
    const data = await neonRequest('grant',{chat_id:target.chatId,purpose:target.purpose,connection_string:connection,access_granted:true});
    NEON.set(target.chatId,{run:data.run,capability:data.capability});
    if (epoch === neonConnectionEpoch && neonDialog.open) {
      neonDialog.close(); await fetchDeskState();
      await runNeonPlan(target.chatId,'Use my project request and needs in this conversation. Inspect the existing schema first. Ask a conversational follow-up if anything is unclear.');
    } else notify('Connected to the original chat. Continue there when ready.');
  } finally { $('neon-plug').disabled = false; }
}));
function clearNeonConnection() { neonConnectionEpoch++; $('neon-connection').value = ''; neonConnectionTarget = null; }
$('neon-close').addEventListener('click', () => neonDialog.close());
neonDialog.addEventListener('cancel',clearNeonConnection);
neonDialog.addEventListener('close',clearNeonConnection);

window.startNeonConversation = function() { switchTab('chat'); $('chat-input').value='I want to create or edit a Neon database'; sendMessage().catch((e)=>notify(e.message)); };
