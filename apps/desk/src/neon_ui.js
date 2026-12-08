// Only the DSN lives in a modal. All database work and approvals live in chat.
// Capabilities stay in this tab's memory, never persisted message interactions.
const NEON = new Map();
let neonConnectionTarget = null;
let neonConnectionEpoch = 0;
const neonDialog = $('neon-dialog');
async function neonRequest(action, payload) {
  const response = await fetch('/api/desk/neon/' + action, { method:'POST', headers:{'Content-Type':'application/json','X-Mosh-Neon-Intent':'user-granted'}, body:JSON.stringify(payload) });
  const data = await response.json();
  if (!response.ok) {
    if ([404,410].includes(response.status) && payload.id) NEON.forEach((session)=>{if(session.run.id===payload.id)session.capability=null;});
    const error = new Error(data.error || 'Neon request failed'); error.status = response.status; throw error; }
  return data;
}
function renderNeonChatInteraction(message, chat) {
  const i = message.interaction;
  if (liveStreams.has(chat.id+':'+message.id)) return '';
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
    approval = `<form class="neon-chat-approval" data-neon-form="execute" ${attrs} data-hash="${esc(i.hash)}" data-approval="${esc(i.approval_id)}"><div class="neon-approval-heading">Review complete? Approve this exact SQL draft</div><div class="neon-confirm-copy"><code>${esc(confirm)}</code><button type="button" class="btn sm neon-copy-confirm" data-neon-copy-confirm>Copy approval text</button></div><label>Paste the approval text below<input name="confirmation" autocomplete="off" spellcheck="false" required aria-label="Confirm exact SQL" /></label><label class="neon-check"><input type="checkbox" name="execution" required /> I approve executing the SQL shown in this message.</label>${i.purpose === 'production' ? '<label class="neon-check"><input type="checkbox" name="production" required /> I reviewed the production risks and will verify access policies, backups and workload behavior separately.</label>' : ''}<p class="neon-approval-status" role="status">Paste the exact approval text and check ${i.purpose === 'production' ? 'both consent boxes' : 'the consent box'} to enable execution. Copying does not run SQL.</p><button type="submit" class="btn sm neon-execute" disabled>Approve &amp; execute this SQL</button></form>`;
  }
  return `${approval}<div class="message-work-state work-success">● Database connected · follow-up edits welcome · 30-minute session</div><div class="neon-chat-actions"><button type="button" class="btn ghost sm" data-neon-action="disconnect" ${attrs} ${disabled}>Disconnect database</button></div><details class="neon-row-preview"><summary>Read sample rows (optional)</summary><p class="hint">Share up to five rows from one inspected table with this chat and AI. Review privacy first; arbitrary secrets in rows cannot be detected automatically. This cancels any previous SQL approval.</p><form data-neon-form="inspect" ${attrs}><label>Table to inspect<input name="table" placeholder="public.projects" required aria-label="Table to inspect" /></label><label class="neon-check"><input type="checkbox" name="rows" required /> I permit reading and sharing this bounded row sample.</label><button type="submit" class="btn ghost sm" ${disabled}>Read &amp; share sample</button></form></details>`;
}
async function runNeonPlan(chatId, requirements) {
  const session = NEON.get(chatId);
  if (!session?.capability) throw new Error('Reconnect privately in this chat before continuing database work.');
  beginChatWork(chatId,'Inspecting schema / planning / independent SQL review…');
  session.run.phase = 'planning'; session.run.hash = null;
  renderActiveChat();
  const refresh = setInterval(() => fetchDeskState().catch(() => {}), 2500);
  try {
    const data = await neonRequest('plan', {id:session.run.id,capability:session.capability,requirements});
    session.run = data.run;
    clearInterval(refresh);
    await fetchDeskState();
    const chat=STATE.chats.find((c)=>c.id===chatId);
    const reply=chat?.messages.findLast((m)=>m.interaction?.run_id===session.run.id);
    if (reply) await presentToolReply(chatId,reply.id);
  } catch (error) { session.run.phase = 'blocked'; finishChatWork(chatId,true);throw error; }
  finally { clearInterval(refresh); await fetchDeskState(); finishChatWork(chatId,session.run.phase === 'blocked'); }
}
async function neonChatWork(work) {
  if (STATE.busy) return;
  const chatId=neonConnectionTarget?.chatId || STATE.activeChatId;
  resetLatestPrompt(chatId);
  beginChatWork(chatId,'Database operation in progress — waiting for confirmation…');
  let failed=false;
  STATE.busy = true; $('send-btn').disabled = true; $('neon-error').textContent = ''; renderActiveChat();
  try { await work(); }
  catch (error) { failed=true; $('neon-error').textContent = error.message; notify(error.message); }
  finally { STATE.busy = false; $('send-btn').disabled = false; await fetchDeskState().catch(() => {}); finishChatWork(chatId,failed || !!chatWork.get(chatId)?.failed); renderActiveChat(); }
}
function updateNeonApproval(form) {
  const input = form.elements.confirmation;
  const exact = input.value === `APPLY ${form.dataset.hash.slice(0,12)}`;
  input.setCustomValidity(exact || !input.value ? '' : 'Paste the exact approval text shown above, including APPLY.');
  const ready = exact && form.elements.execution.checked && (!form.elements.production || form.elements.production.checked);
  form.querySelector('.neon-execute').disabled = !ready || STATE.busy;
  form.querySelector('.neon-approval-status').textContent = ready ? 'Ready to execute only the SQL shown above. This will change your database.' : !exact ? 'Paste the exact approval text above. Copying does not run SQL.' : 'Check the required consent boxes to enable execution.';
}
$('messages').addEventListener('input', (event) => {
  const form = event.target.closest('[data-neon-form="execute"]');
  if (form) updateNeonApproval(form);
});
$('messages').addEventListener('click', (event) => {
  const copy = event.target.closest('[data-neon-copy-confirm]');
  if (copy) {
    const form = copy.closest('form');
    copyChatContent(copy, `APPLY ${form.dataset.hash.slice(0,12)}`);
    return;
  }

  const button = event.target.closest('[data-neon-action]');
  if (!button || STATE.busy || button.dataset.neonChat !== STATE.activeChatId) return;
  const chatId = button.dataset.neonChat;
  if (button.dataset.neonAction === 'purpose') { $('chat-input').value = button.dataset.purpose; sendMessage().catch((e) => notify(e.message)); }
  if (button.dataset.neonAction === 'connect') {
    neonConnectionTarget = {chatId,purpose:button.dataset.purpose};
    $('neon-connection').value = ''; $('neon-save-connection').checked = false; $('neon-use-saved').checked = false; $('neon-access-consent').checked = false; $('neon-error').textContent = '';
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
    beginChatWork(chatId,'Executing approved SQL transaction — awaiting COMMIT…');
    try {
      const data = await neonRequest('execute',{id:session.run.id,capability:session.capability,hash:form.dataset.hash,approval_id:form.dataset.approval,confirmation:String(fields.get('confirmation')),execution_approved:fields.get('execution') === 'on',production_ack:fields.get('production') === 'on'});
      session.run = data.run;
      session.expiresAt=Date.now()+(data.run.expires_in_seconds || 1800)*1000;
      if (data.run.phase === 'verification_required') throw new Error(data.run.error || 'Verify the database outcome before continuing.');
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
  const useSaved=$('neon-use-saved').checked, saveConnection=$('neon-save-connection').checked;
  if (!connection && !useSaved) throw new Error('Enter the connection string privately or choose your saved connection.');
  if (useSaved && (connection || saveConnection)) throw new Error('Choose a saved connection OR paste a new one, not both.');
  const epoch = neonConnectionEpoch;
  $('neon-plug').disabled = true;
  try {
    const data = await neonRequest('grant',{chat_id:target.chatId,purpose:target.purpose,connection_string:connection,access_granted:true,use_saved:useSaved,save_connection:saveConnection});
    NEON.set(target.chatId,{run:data.run,capability:data.capability,expiresAt:Date.now()+(data.run.expires_in_seconds || 1800)*1000});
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

$('neon-forget-saved').addEventListener('click',()=>neonChatWork(async()=>{
  if (!neonConnectionTarget) return;
  await neonRequest('forget-saved',{chat_id:neonConnectionTarget.chatId});
  $('neon-use-saved').checked=false;
  notify('Saved connection removed from the OS keyring. Active sessions are unchanged.');
}));

// Do not leave a green connected claim after the server's access window expires.
setInterval(()=>{
  let changed=false;
  NEON.forEach((session)=>{if(session.capability && session.expiresAt<=Date.now()){session.capability=null;changed=true;}});
  if(changed)renderActiveChat();
},5000);
