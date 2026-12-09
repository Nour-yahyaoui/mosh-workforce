
const $ = (id) => document.getElementById(id);

let STATE = {
  brain_url: 'https://mosh-workforce.onrender.com',
  token: '',
  user: 'local',
  activity: [],
  usage: {},
  chats: [],
  localAgents: [],
  pendingSkills: [],
  activeChatId: null,
  activeTab: 'chat',
  busy: false,
  brainOnline: null,
};

function esc(s) {
  return String(s ?? '')
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function fmtTime(ts) {
  if (!ts) return '';
  const d = new Date(ts);
  const p = (n) => String(n).padStart(2, '0');
  return `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
}

function fmtDateTime(ts) {
  if (!ts) return '—';
  const d = new Date(ts);
  const p = (n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${fmtTime(ts)}`;
}

// Vendored CommonMark/GFM-style Markdown parser, embedded by Rust (no CDN).
// Raw HTML is disabled; markdown-it also rejects unsafe link protocols.
const markdown = window.markdownit({ html: false, breaks: false, linkify: false, typographer: false });
// Display-only SQL lexer. Escape every token; preserve exact source for copying.
function highlightSql(source) {
  const tokens = /(--[^\r\n]*|\/\*[\s\S]*?(?:\*\/|$)|\$([A-Za-z_][A-Za-z_0-9]*|)\$[\s\S]*?\$\2\$|'(?:''|[^'])*'|"(?:""|[^"])*"|\b\d+(?:\.\d+)?\b|\b[A-Za-z_][A-Za-z_0-9]*\b)/g;
  const keywords = new Set('SELECT FROM WHERE AS AND OR NOT NULL TRUE FALSE CREATE ALTER TABLE SCHEMA INDEX UNIQUE ON ADD COLUMN DEFAULT PRIMARY KEY FOREIGN REFERENCES CHECK CONSTRAINT IF EXISTS BEGIN COMMIT ROLLBACK INSERT INTO VALUES UPDATE SET DELETE DROP JOIN LEFT RIGHT INNER OUTER ORDER BY GROUP HAVING LIMIT OFFSET RETURNING DISTINCT WITH ASC DESC CASCADE'.split(' '));
  const types = new Set('UUID TEXT VARCHAR CHAR BOOLEAN BOOL INTEGER INT BIGINT SMALLINT NUMERIC DECIMAL REAL DOUBLE PRECISION DATE TIMESTAMP TIMESTAMPTZ TIME JSON JSONB BYTEA SERIAL BIGSERIAL'.split(' '));
  let result = '', end = 0;
  for (const match of source.matchAll(tokens)) {
    const value = match[0], upper = value.toUpperCase();
    const kind = value.startsWith('--') || value.startsWith('/*') ? 'comment' : value[0] === "'" || value[0] === '$' ? 'string' : value[0] === '"' ? 'identifier' : /^\d/.test(value) ? 'number' : keywords.has(upper) ? 'keyword' : types.has(upper) ? 'type' : '';
    result += esc(source.slice(end, match.index)) + (kind ? `<span class="sql-${kind}">${esc(value)}</span>` : esc(value));
    end = match.index + value.length;
  }
  return result + esc(source.slice(end));
}
// Lightweight display lexer, not a compiler. Escape every token; unfinished
// strings/comments are valid while the model is streaming a code block.
function highlightCode(source, language) {
  if (/^(sql|pgsql|postgres|postgresql)$/i.test(language)) return highlightSql(source);
  const rust = /^(rs|rust)$/i.test(language);
  if (!rust && !/^(ts|typescript|tsx)$/i.test(language)) return esc(source);
  const keywords = new Set((rust
    ? 'as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while'
    : 'abstract as async await break case catch class const continue declare default delete do else enum export extends false finally for from function get if implements import in infer instanceof interface is keyof let namespace never new null of private protected public readonly return satisfies set static super switch this throw true try type typeof undefined var void while yield').split(' '));
  const types = new Set((rust
    ? 'bool char str String Vec Option Result Some None Ok Err Box usize isize u8 u16 u32 u64 u128 i8 i16 i32 i64 i128 f32 f64'
    : 'any unknown string number boolean bigint symbol object Array Promise Record Partial Required Readonly Pick Omit').split(' '));
  const tokens = rust
    ? /\/\/[^\r\n]*|\/\*|(?:br|cr|r)(#{0,255})"[\s\S]*?(?:"\1|$)|(?:b|c)?"(?:\\[\s\S]|[^"\\])*(?:"|$)|b?'(?:\\(?:u\{[\da-fA-F_]+\}|x[\da-fA-F]{2}|[\s\S])|[^'\\\r\n])'|'[A-Za-z_]\w*|\b\d[\w.]*|\b[A-Za-z_]\w*/g
    : /\/\/[^\r\n]*|\/\*[\s\S]*?(?:\*\/|$)|"(?:\\[\s\S]|[^"\\])*(?:"|$)|'(?:\\[\s\S]|[^'\\])*(?:'|$)|`(?:\\[\s\S]|[^`\\])*(?:`|$)|\b\d[\w.]*|\b[A-Za-z_$][\w$]*/g;
  let result = '', end = 0, match;
  while ((match = tokens.exec(source))) {
    let value = match[0];
    if (rust && value === '/*') {
      // Rust block comments nest; do not interpret their contents as code.
      let depth = 1, at = tokens.lastIndex;
      while (depth && at < source.length) {
        const pair = source.slice(at, at + 2);
        if (pair === '/*') { depth++; at += 2; }
        else if (pair === '*/') { depth--; at += 2; }
        else at++;
      }
      value = source.slice(match.index, at); tokens.lastIndex = at;
    }
    const kind = value.startsWith('//') || value.startsWith('/*') ? 'comment'
      : /^(?:(?:br|cr|r)#{0,255}"|[bc]?["']|`)/.test(value) && !(rust && /^'[A-Za-z_]\w*$/.test(value)) ? 'string'
      : /^\d/.test(value) ? 'number' : keywords.has(value) ? 'keyword'
      : types.has(value) || /^[A-Z]/.test(value) ? 'type'
      : /^'/.test(value) || /^\s*[!(]/.test(source.slice(tokens.lastIndex)) ? 'identifier' : '';
    result += esc(source.slice(end, match.index)) + (kind ? `<span class="syntax-${kind}">${esc(value)}</span>` : esc(value));
    end = tokens.lastIndex;
  }
  return result + esc(source.slice(end));
}
markdown.renderer.rules.fence = (tokens, idx) => {
  const token = tokens[idx];
  const language = token.info.trim().split(/\s+/)[0] || 'text';
  return `<div class="code-block"><div class="code-block-header"><span>${esc(language)}</span><div class="code-actions"><button type="button" class="msg-copy-btn" data-download-code="${esc(language)}" aria-label="Download code as a file">Download file</button><button type="button" class="msg-copy-btn" data-copy-code aria-label="Copy code">Copy code</button></div></div><pre tabindex="0" aria-label="${esc(language)} code"><code>${highlightCode(token.content, language)}</code></pre></div>`;
};
// Indented code gets the same copy affordance as fenced code, including while
// a model is still streaming an unfinished fence.
markdown.renderer.rules.code_block = markdown.renderer.rules.fence;
const defaultLinkOpen = markdown.renderer.rules.link_open || ((tokens, idx, options, env, self) => self.renderToken(tokens, idx, options));
markdown.renderer.rules.link_open = (tokens, idx, options, env, self) => {
  tokens[idx].attrSet('target', '_blank');
  tokens[idx].attrSet('rel', 'noopener noreferrer');
  return defaultLinkOpen(tokens, idx, options, env, self);
};
// Do not send silent third-party image requests from model-authored Markdown.
markdown.renderer.rules.image = (tokens, idx) => `<span class="markdown-image">[Image: ${esc(tokens[idx].content)}]</span>`;
function renderMarkdown(raw) {
  return `<div class="md">${markdown.render(String(raw || ''))}</div>`;
}

async function writeClipboard(text) {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return;
    }
  } catch { /* Fall back for denied permission or insecure LAN origins. */ }
  const previousFocus = document.activeElement;
  const selection = window.getSelection();
  const ranges = selection ? Array.from({ length: selection.rangeCount }, (_, i) => selection.getRangeAt(i).cloneRange()) : [];
  const field = document.createElement('textarea');
  field.value = text;
  field.setAttribute('aria-label', 'Copy text');
  field.style.cssText = 'position:fixed;top:0;left:-9999px;opacity:0';
  document.body.appendChild(field);
  field.select();
  let copied = false;
  try { copied = document.execCommand('copy'); }
  finally {
    field.remove();
    previousFocus?.focus({ preventScroll: true });
    if (selection) { selection.removeAllRanges(); ranges.forEach((range) => selection.addRange(range)); }
  }
  if (!copied) throw new Error('Clipboard unavailable. Select the text and copy it manually.');
}

async function copyChatContent(button, text) {
  const original = button.textContent;
  try {
    await writeClipboard(text);
    button.textContent = 'Copied';
    notify('Copied to clipboard');
  } catch (error) {
    button.textContent = 'Copy failed';
    notify(error.message || 'Copy failed. Select the text and copy it manually.');
  }
  setTimeout(() => { if (button.isConnected) button.textContent = original; }, 1800);
}

// ---- Small Inline SVG Shapes: Integration & Merge Topology ----------------
// Renders live geometric SVG shapes illustrating:
//   Skills (hexagon) + Local Memory (cylinder)
//     -> mosh-desk (/agents local gateway) <-> mosh-brain (diamond/circle)
//     -> Sequential local /agents/<id> capsules (one-by-one mechanics)
//     -> Bezier merge curves -> Merge Junction (⊕) -> Merged Deliverable
function renderIntegrationSvg(run) {
  const agents = run.agents || [];
  const n = Math.max(agents.length, 1);
  const height = Math.max(185, 62 + n * 44);
  const midY = Math.round(height / 2);
  const skillCount = (run.skills || []).length;
  const memCount = run.memory_turns_count || 0;
  const isRunning = run.stage === 'downloading' || run.stage === 'running' || run.stage === 'merging';
  const isReady = run.stage === 'ready';

  const agentY = (i) => {
    if (n === 1) return midY;
    const span = Math.min(height - 64, (n - 1) * 44);
    const start = midY - span / 2;
    return Math.round(start + (i * span) / (n - 1));
  };

  let paths = '';
  let agentShapes = '';

  // Input -> Desk (/agents) connectors
  const skillStroke = skillCount > 0 ? 'var(--text)' : 'var(--border-light)';
  paths += `<path d="M 94,${midY - 28} C 118,${midY - 28} 118,${midY + 6} 142,${midY + 6}" fill="none" stroke="${skillStroke}" stroke-width="1.7" ${skillCount > 0 && isRunning ? 'class="svg-flow-active"' : ''}/>`;
  paths += `<path d="M 94,${midY + 34} C 118,${midY + 34} 118,${midY + 16} 142,${midY + 16}" fill="none" stroke="var(--text)" stroke-width="1.7" ${isRunning ? 'class="svg-flow-active"' : ''}/>`;

  // Desk (/agents) <-> Mosh Brain vertical link
  paths += `<line x1="196" y1="54" x2="196" y2="${midY - 12}" stroke="var(--text)" stroke-width="1.8" stroke-dasharray="4 3" ${isRunning ? 'class="svg-flow-active"' : ''}/>`;

  agents.forEach((ag, i) => {
    const y = agentY(i);
    const st = ag.status || 'pending';
    let stroke = 'var(--border-light)';
    let fill = 'var(--surface)';
    let dot = 'var(--faint)';
    let badge = ag.installed_now ? '/agents ✓' : 'GH ↓';
    if (st === 'downloading') { stroke = 'var(--muted)'; dot = 'var(--muted)'; badge = 'GitHub ↓'; }
    else if (st === 'ready_local') { stroke = 'var(--text)'; dot = 'var(--text)'; badge = '/agents ✓'; }
    else if (st === 'running') { stroke = 'var(--text)'; fill = 'var(--surface-2)'; dot = 'var(--text)'; badge = ag.active_phase || 'running'; }
    else if (st === 'done') { stroke = 'var(--text)'; fill = 'var(--surface-2)'; dot = 'var(--text)'; badge = 'merged ✓'; }
    else if (st === 'error') { stroke = 'var(--text)'; dot = 'var(--text)'; badge = 'error'; }

    const edgeActive = st === 'running' || st === 'downloading';
    // Gateway /agents <-> Agent capsule
    paths += `<path d="M 250,${midY + 10} C 280,${midY + 10} 280,${y} 308,${y}" fill="none" stroke="${stroke}" stroke-width="1.7" ${edgeActive ? 'class="svg-flow-active"' : ''}/>`;

    // Sequential step arrow from agent i -> i+1
    if (i + 1 < agents.length) {
      const yNext = agentY(i + 1);
      paths += `<line x1="382" y1="${y + 16}" x2="382" y2="${yNext - 16}" stroke="var(--border-light)" stroke-width="1.3" stroke-dasharray="2 2"/>`;
    }

    // Agent capsule -> Merge junction Bezier
    const mergeStroke = st === 'done' || isReady ? 'var(--text)' : st === 'running' ? 'var(--text)' : 'var(--border)';
    paths += `<path d="M 456,${y} C 495,${y} 495,${midY + 10} 528,${midY + 10}" fill="none" stroke="${mergeStroke}" stroke-width="1.8" ${st === 'running' || run.stage === 'merging' ? 'class="svg-flow-active"' : ''}/>`;

    agentShapes += `
      <g transform="translate(308, ${y - 16})">
        <rect width="148" height="32" rx="8" fill="${fill}" stroke="${stroke}" stroke-width="1.5"/>
        <circle cx="13" cy="16" r="4.5" fill="${dot}"/>
        <text x="24" y="14" fill="var(--text)" font-size="10" font-weight="700" font-family="sans-serif">${i + 1}. ${esc(ag.id)}</text>
        <text x="24" y="25" fill="var(--muted)" font-size="8.5" font-family="monospace">${esc(badge)}</text>
      </g>`;
  });

  // Skill direct merge arc into Merge node when skills are attached
  if (skillCount > 0) {
    paths += `<path d="M 56,${midY - 44} C 220,6 440,6 544,${midY - 6}" fill="none" stroke="var(--muted)" stroke-width="1.3" stroke-dasharray="3 3"/>`;
  }

  const mergeColor = isReady ? 'var(--text)' : run.stage === 'merging' ? 'var(--text)' : 'var(--border-light)';
  const outStroke = isReady ? 'var(--text)' : 'var(--border)';
  const artCount = (run.artifacts || []).length;

  return `
  <svg viewBox="0 0 680 ${height}" role="img" aria-label="Mosh Desk integration and merge diagram">
    ${paths}

    <!-- Skill Hexagon Shape -->
    <g transform="translate(18, ${midY - 46})">
      <polygon points="14,0 62,0 76,18 62,36 14,36 0,18" fill="var(--surface)" stroke="${skillStroke}" stroke-width="1.5"/>
      <text x="38" y="16" text-anchor="middle" fill="var(--text)" font-size="9" font-weight="700" font-family="sans-serif">SKILLS</text>
      <text x="38" y="27" text-anchor="middle" fill="var(--muted)" font-size="8.5" font-family="monospace">${skillCount} file${skillCount === 1 ? '' : 's'}</text>
    </g>

    <!-- Local Memory Cylinder/Stack Shape -->
    <g transform="translate(18, ${midY + 16})">
      <rect x="2" y="6" width="72" height="28" rx="6" fill="var(--surface)" stroke="var(--text)" stroke-width="1.4"/>
      <ellipse cx="38" cy="6" rx="36" ry="5" fill="var(--surface-2)" stroke="var(--text)" stroke-width="1.2"/>
      <text x="38" y="21" text-anchor="middle" fill="var(--text)" font-size="8.5" font-weight="700" font-family="sans-serif">MEMORY</text>
      <text x="38" y="30" text-anchor="middle" fill="var(--muted)" font-size="8" font-family="monospace">${memCount} saved</text>
    </g>

    <!-- Mosh Brain Diamond/Node -->
    <g transform="translate(138, 12)">
      <rect width="116" height="40" rx="20" fill="var(--surface-2)" stroke="var(--text)" stroke-width="1.6"/>
      <polygon points="22,12 30,20 22,28 14,20" fill="var(--text)"/>
      <text x="37" y="19" fill="var(--text)" font-size="10" font-weight="800" font-family="sans-serif">MOSH BRAIN</text>
      <text x="37" y="30" fill="var(--muted)" font-size="8" font-family="monospace">planner + LLM</text>
    </g>

    <!-- Local mosh-desk /agents Gateway Hub -->
    <g transform="translate(142, ${midY - 12})">
      <rect width="108" height="44" rx="10" fill="var(--surface-2)" stroke="var(--text)" stroke-width="1.7"/>
      <text x="54" y="18" text-anchor="middle" fill="var(--text)" font-size="9.5" font-weight="800" font-family="sans-serif">MOSH-DESK</text>
      <text x="54" y="31" text-anchor="middle" fill="var(--text)" font-size="8.5" font-family="monospace">POST /agents</text>
    </g>

    <!-- Sequential Local /agents Capsules -->
    ${agentShapes}

    <!-- Merge Junction Shape (Concentric Ring + Inner Diamond) -->
    <g transform="translate(544, ${midY + 10})">
      <circle r="16" fill="var(--surface)" stroke="${mergeColor}" stroke-width="2"/>
      <polygon points="0,-7 7,0 0,7 -7,0" fill="${mergeColor}"/>
      <text x="0" y="28" text-anchor="middle" fill="var(--muted)" font-size="8" font-family="monospace">MERGE</text>
    </g>

    <line x1="560" y1="${midY + 10}" x2="588" y2="${midY + 10}" stroke="${outStroke}" stroke-width="2"/>

    <!-- Final Merged Deliverable Shape -->
    <g transform="translate(588, ${midY - 12})">
      <rect width="78" height="44" rx="9" fill="${isReady ? 'var(--surface-2)' : 'var(--surface)'}" stroke="${outStroke}" stroke-width="1.6"/>
      <text x="39" y="19" text-anchor="middle" fill="${isReady ? 'var(--text)' : 'var(--text)'}" font-size="9.5" font-weight="800" font-family="sans-serif">${isReady ? 'MERGED ✓' : 'OUTPUT'}</text>
      <text x="39" y="31" text-anchor="middle" fill="var(--muted)" font-size="8" font-family="monospace">${artCount} file${artCount === 1 ? '' : 's'}</text>
    </g>
  </svg>`;
}

// Presentation is independent from transport: keep every received character,
// reveal at a readable cadence, and bound the final animation tail to four seconds.
let streamSpeed = 'calm';
try { const saved = localStorage.getItem('mosh-desk-stream-speed'); if (['calm', 'balanced', 'instant'].includes(saved)) streamSpeed = saved; } catch {}
const liveStreams = new Map();
function createStreamPresenter(onPaint, getRate = () => 60, initial = '') {
  let received = initial, visible = initial, characters = [], cursor = 0, timer = null;
  let ended = false, settled = false, immediate = false, deadline = null, lastTick = performance.now();
  let resolve;
  const finished = new Promise((done) => { resolve = done; });
  const settle = () => { if (ended && cursor === characters.length && !settled) { settled = true; clearTimeout(timer); timer = null; resolve(); } };
  const paintAll = () => { cursor = characters.length; visible = received; onPaint(visible); settle(); };
  const tick = () => {
    timer = null;
    const now = performance.now();
    const elapsed = Math.min(100, Math.max(16, now - lastTick)) / 1000;
    lastTick = now;
    const rate = getRate();
    if (immediate || !Number.isFinite(rate)) { paintAll(); return; }
    const remaining = characters.length - cursor;
    const catchup = deadline === null ? remaining / 4 : remaining / Math.max(.016, (deadline - now) / 1000);
    const count = Math.max(1, Math.ceil(Math.max(rate, catchup) * elapsed));
    visible += characters.slice(cursor, cursor + count).join('');
    cursor = Math.min(characters.length, cursor + count);
    onPaint(visible);
    settle();
    if (cursor < characters.length) schedule();
  };
  const schedule = () => { if (timer === null && !settled) { lastTick = performance.now(); timer = setTimeout(tick, 32); } };
  return {
    push(text) {
      if (ended) return;
      received += text;
      for (const character of text) characters.push(character); // never split surrogate pairs
      if (immediate || !Number.isFinite(getRate())) paintAll();
      else schedule();
    },
    finish() { ended = true; deadline = performance.now() + 4000; settle(); if (!settled) schedule(); return finished; },
    flush() { immediate = true; clearTimeout(timer); timer = null; paintAll(); },
    finished,
  };
}
function presentationRate() {
  return document.hidden || matchMedia('(prefers-reduced-motion: reduce)').matches || streamSpeed === 'instant'
    ? Infinity : streamSpeed === 'balanced' ? 120 : 60;
}
// Track real operations, separately from the visual stream tail. A finished
// paragraph is not a finished job; keep the cockpit visible above the composer.
const chatWork = new Map();
function beginChatWork(chatId, label) {
  chatWork.set(chatId,{label,started:Date.now(),running:true,failed:false}); updateStreamToolbar();
}
function finishChatWork(chatId, failed=false) {
  const work=chatWork.get(chatId);
  if (work) {
    const chat=STATE.chats.find((c)=>c.id===chatId);
    const last=chat?.messages.findLast((m)=>m.interaction)?.interaction;
    work.running=false;work.failed=failed;
    work.label=failed?'Needs attention — see the error above':last?.kind==='neon-approval'?'Draft ready — awaiting your SQL approval. Nothing executed.':'Step complete — ready for your next instruction';
  }
  updateStreamToolbar();
}
function updateStreamToolbar() {
  const chat=STATE.chats.find((c)=>c.id===STATE.activeChatId);
  const entry = [...liveStreams.values()].find((stream) => stream.chatId === STATE.activeChatId);
  const work=chatWork.get(STATE.activeChatId);
  const pending=chat?.messages.findLast((m)=>m.status==='streaming' || ['downloading','running','merging'].includes(m.run?.stage));
  const running=!!entry || !!work?.running || !!pending;
  const toolbar=$('stream-toolbar');
  toolbar.hidden= !entry && !work && !pending;
  toolbar.dataset.state=running?'running':work?.failed?'error':'done';
  toolbar.setAttribute('aria-busy',String(running));
  const label=entry ? entry.networkDone?'Finishing reply — still revealing received content…':entry.visible?'Writing response — job still in progress…':'Thinking — waiting for the first response…' : pending?.text && pending.author?.includes('Neon') ? pending.text : work?.running ? work.label : pending ? 'Agents working — job still in progress…' : work?.label;
  const elapsed=work?.running ? ` · ${Math.floor((Date.now()-work.started)/1000)}s` : '';
  $('stream-status').textContent=(running?'':work?.failed?'! ':'✓ ')+(label||'Working…')+elapsed;
  $('reveal-now-btn').hidden=!entry;
  const box=$('messages');
  const away=box.scrollHeight-box.scrollTop-box.clientHeight>80;
  $('jump-latest-btn').textContent=away&&running?'Live work below ↓':'Jump to latest';
}
setInterval(updateStreamToolbar,1000);
$('messages').addEventListener('scroll',updateStreamToolbar,{passive:true});
const latestPrompts=new Map();
let latestPromptEnabled=true;
try {latestPromptEnabled=localStorage.getItem('mosh-desk-latest-prompt')!=='off';}catch{}
function resetLatestPrompt(chatId){latestPrompts.set(chatId,{signature:'',dismissed:false,unseen:false});}
function updateLatestPrompt(){
  const chat=STATE.chats.find((c)=>c.id===STATE.activeChatId),notice=$('latest-message-notice');
  if(!chat || STATE.activeTab!=='chat' || !latestPromptEnabled){notice.hidden=true;return;}
  let state=latestPrompts.get(chat.id);if(!state){resetLatestPrompt(chat.id);state=latestPrompts.get(chat.id);}
  const messages=chatDisplayMessages(chat),last=messages.at(-1);
  const visible=last && liveStreams.get(chat.id+':'+last.id)?.visible;
  const signature=messages.length+':'+(last?.id||'')+':'+(visible??last?.text??'').length+':'+JSON.stringify(last?.run||last?.interaction||null);
  const box=$('messages'),away=box.scrollHeight-box.scrollTop-box.clientHeight>100;
  if(!away){state.unseen=false;}
  else if(state.signature && signature!==state.signature){state.unseen=true;}
  state.signature=signature;
  notice.hidden=!away || !state.unseen || state.dismissed;
}
function setLatestPromptEnabled(enabled){
  latestPromptEnabled=enabled;$('latest-prompt-setting').checked=enabled;
  try{localStorage.setItem('mosh-desk-latest-prompt',enabled?'on':'off');}catch{}
  updateLatestPrompt();
}
$('messages').addEventListener('scroll',updateLatestPrompt,{passive:true});
$('dismiss-latest-prompt').addEventListener('click',()=>{const state=latestPrompts.get(STATE.activeChatId);if(state)state.dismissed=true;updateLatestPrompt();});
$('disable-latest-prompt').addEventListener('click',()=>setLatestPromptEnabled(false));
$('latest-prompt-setting').checked=latestPromptEnabled;
$('latest-prompt-setting').addEventListener('change',(event)=>setLatestPromptEnabled(event.target.checked));
function jumpToLatest(){const box=$('messages');box.scrollTop=box.scrollHeight;updateLatestPrompt();}
$('latest-prompt-jump').addEventListener('click',jumpToLatest);
document.addEventListener('visibilitychange', () => { if (document.hidden) liveStreams.forEach((entry) => entry.presenter.flush()); });
// Non-SSE tool replies share the same paced presentation and completion signal.
async function presentToolReply(chatId, messageId) {
  const chat=STATE.chats.find((c)=>c.id===chatId);
  const msg=chat?.messages.find((m)=>m.id===messageId);
  if (!msg || !msg.text) return;
  const key=chatId+':'+messageId, status=msg.status;
  const entry={chatId,visible:'',networkDone:true,presenter:null};
  entry.presenter=createStreamPresenter((text)=>{entry.visible=text;if(STATE.activeChatId===chatId)renderActiveChat();},presentationRate);
  liveStreams.set(key,entry);msg.status='streaming';renderActiveChat();
  entry.presenter.push(msg.text);
  await entry.presenter.finish();
  msg.status=status;liveStreams.delete(key);renderActiveChat();
}


// ---- State Sync & Brain Health --------------------------------------------

async function fetchDeskState() {
  const r = await fetch('/api/desk/state');
  const j = await r.json();
  STATE.brain_url = j.state.brain_url;
  STATE.token = j.state.token;
  STATE.user = j.state.user;
  STATE.activity = j.state.activity || [];
  STATE.usage = j.state.usage || {};
  const receivingChats = STATE.chats.filter((chat) => [...liveStreams.values()].some((stream) => stream.chatId === chat.id) || chat.id.startsWith('pending-chat-'));
  STATE.chats = (j.state.chats || []).map((chat) => receivingChats.find((local) => local.id === chat.id) || chat);
  receivingChats.forEach((chat) => { if (!STATE.chats.some((saved) => saved.id === chat.id)) STATE.chats.unshift(chat); });
  STATE.localAgents = j.local_agents || [];

  updateSidebarFooter();
  renderChatList();
  renderActiveChat();
  if (STATE.activeTab === 'activity') renderActivityView();
  if (STATE.activeTab === 'usage') renderUsageView();
  if (STATE.activeTab === 'agents') renderLocalAgentsGrid();
}

function updateSidebarFooter() {
  $('foot-url').textContent = document.documentElement.dataset.workspaceHost==='brain' ? location.origin : STATE.brain_url;
  $('foot-user').textContent = 'user: ' + (STATE.user || 'local');
  const name = STATE.user && STATE.user !== 'local' ? STATE.user : 'there';
  $('greeting-name').textContent = name;
  $('user-avatar').textContent = name === 'there' ? 'M' : Array.from(name)[0].toUpperCase();
  const installedCount = (STATE.localAgents || []).filter((a) => a.installed).length;
  $('nav-agents-badge').textContent = `${installedCount}/${(STATE.localAgents || []).length}`;
}

let healthCheckPending = false;
async function checkBrainHealth() {
  if (healthCheckPending) return;
  healthCheckPending = true;
  const pill = $('status-pill');
  const lbl = $('status-label');
  pill.setAttribute('aria-busy', 'true');
  // Retain the last known label/dot while refreshing; no width jump or false offline state.
  try {
    const r = await fetch('/api/desk/brain-health', { signal: AbortSignal.timeout(12000) });
    if (!r.ok) throw new Error('Health HTTP ' + r.status);
    const j = await r.json();
    STATE.brainOnline = j.ok === true;
    pill.className = 'pill ' + (STATE.brainOnline ? 'online' : 'offline');
    lbl.textContent = STATE.brainOnline ? 'Online' : 'Offline';
  } catch {
    STATE.brainOnline = false;
    pill.className = 'pill offline';
    lbl.textContent = 'Offline';
  } finally {
    pill.setAttribute('aria-busy', 'false');
    healthCheckPending = false;
  }
}

// ---- Model tiers (settings) -----------------------------------------------
// The brain routes by role: thinking (planning, cheap) and coding (heavy work, pinned).
// This panel only ever shows route names and model ids — never a key.
function describeTier(label, entries, fallback) {
  if (!entries || !entries.length) {
    return `<div class="provider-tier"><strong>${label}</strong><span class="muted">${fallback}</span></div>`;
  }
  const one = entries[0];
  const models = (one.models || []).join(', ') || 'no model named';
  const keys = one.keys === 1 ? '1 key' : `${one.keys || 0} keys`;
  return `<div class="provider-tier"><strong>${label}</strong><span>${one.provider} · ${models} · ${keys}</span></div>`;
}

async function loadProviderTiers() {
  const host = $('provider-tiers');
  if (!host) return;
  try {
    const r = await fetch('/api/desk/brain-proxy/providers', { signal: AbortSignal.timeout(12000) });
    if (!r.ok) throw new Error('HTTP ' + r.status);
    const j = await r.json();
    const roles = j.roles || {};
    host.innerHTML =
      describeTier('Thinking', roles.thinking, 'Not configured — set GROQ_API_KEY_1 on the brain.') +
      describeTier('Coding', roles.coding, 'Not configured — heavy work runs on thinking.');
  } catch {
    host.innerHTML = '<p class="hint">The brain is offline, so the configured tiers are unknown.</p>';
  }
}

// ---- Navigation -----------------------------------------------------------

function switchTab(tab) {
  STATE.activeTab = tab;
  document.querySelectorAll('[data-tab]').forEach((el) => {
    el.classList.toggle('active', el.dataset.tab === tab);
    if (el.dataset.tab === tab) el.setAttribute('aria-current', 'page');
    else el.removeAttribute('aria-current');
  });
  document.querySelectorAll('.view').forEach((v) => {
    v.classList.toggle('active', v.id === 'view-' + tab);
  });
  const titles = {
    chat: 'Home · mosh-desk',
    agents: 'Agents · mosh-desk',
    tools: 'Tools',
    files: 'Files & Workspace Artifacts',
    activity: 'Activity',
    usage: 'Usage',
    settings: 'Settings',
  };
  $('topbar-title').textContent = titles[tab] || 'Mosh Desk';
  if(tab!=='chat') $('latest-message-notice').hidden=true;
  toggleMobileChatList(false);
  if (tab === 'agents') loadAgentsTab();
  if (tab === 'tools') loadToolsTab();
  if (tab === 'files') loadFilesTab();
  if (tab === 'activity') renderActivityView();
  if (tab === 'usage') renderUsageView();
  if (tab === 'settings') { hydrateSettingsView(); loadProviderTiers(); }

}

// ---- Chats & Skill Uploads ------------------------------------------------

function toggleMobileChatList(open) {
  const list = $('chat-list');
  const ov = $('chat-overlay');
  const next = open !== undefined ? open : !list.classList.contains('open');
  if (next && STATE.activeTab !== 'chat') switchTab('chat');
  list.classList.toggle('open', next);
  list.inert = !next;
  ov.classList.toggle('open', next);
  document.querySelectorAll('[aria-controls="chat-list"]').forEach((button) => button.setAttribute('aria-expanded', String(next)));
  if (next) $('close-chats-btn').focus({ preventScroll: true });
  else if (list.contains(document.activeElement)) (innerWidth <= 760 ? $('mobile-history-btn') : $('mobile-list-btn')).focus({ preventScroll: true });
}

async function createNewChat() {
  const r = await fetch('/api/desk/chats', { method: 'POST' });
  if (!r.ok) throw new Error('Could not create chat');
  const chat = await r.json();
  STATE.chats.unshift(chat);
  STATE.activeChatId = chat.id;
  toggleMobileChatList(false);
  renderChatList();
  renderActiveChat();
}

window.selectChat = function(id) {
  STATE.activeChatId = id;
  toggleMobileChatList(false);
  renderChatList();
  renderActiveChat();
};

window.deleteChatById = async function(ev, id) {
  ev.stopPropagation();
  if(id.startsWith('pending-chat-') && STATE.busy){notify('This conversation is still being created. Please wait before deleting it.');return;}
  const deleted = id.startsWith('pending-chat-') ? {ok:true} : await fetch('/api/desk/chats/' + encodeURIComponent(id), { method: 'DELETE' });
  if (!deleted.ok) { const data = await deleted.json(); notify(data.error || 'Could not delete this chat'); return; }
  STATE.chats = STATE.chats.filter((c) => c.id !== id);
  pendingTurns.delete(id);chatWork.delete(id);latestPrompts.delete(id);
  if (STATE.activeChatId === id) {
    STATE.activeChatId = STATE.chats[0]?.id || null;
  }
  renderChatList();
  renderActiveChat();
};

function renderChatList() {
  const box = $('chat-list-items');
  if (!STATE.chats.length) {
    box.innerHTML = '<div class="chat-list-empty">No chats yet. Click <b>+ New</b> or send a message to start an isolated session.</div>';
    return;
  }
  box.innerHTML = STATE.chats
    .map(
      (c) => `
      <div class="chat-history-row"><button class="chat-item ${c.id === STATE.activeChatId ? 'active' : ''}" onclick="selectChat('${esc(c.id)}')">
        <span class="chat-item-main">
          <span class="chat-item-title">${esc(c.title || 'New chat')}</span>
          <span class="chat-item-sub">${(c.messages || []).length} msg · local memory</span>
        </span>
      </button><button class="chat-item-del" aria-label="Delete ${esc(c.title || 'chat')}" title="Delete chat" onclick="deleteChatById(event, '${esc(c.id)}')">${ICONS['trash-2'] || '×'}</button></div>`
    )
    .join('');
}

function renderPendingSkills() {
  const bar = $('pending-skills');
  if (!STATE.pendingSkills.length) {
    bar.style.display = 'none';
    bar.innerHTML = '';
    return;
  }
  bar.style.display = 'flex';
  bar.innerHTML = STATE.pendingSkills
    .map(
      (s) => `
      <span class="skill-chip">
        ${ICONS['file-text'] || ''} ${esc(s.name)} <small>(${s.size}B)</small>
        <button type="button" title="Remove skill" onclick="removePendingSkill('${esc(s.id)}')">&times;</button>
      </span>`
    )
    .join('');
}

window.removePendingSkill = function(id) {
  STATE.pendingSkills = STATE.pendingSkills.filter((s) => s.id !== id);
  renderPendingSkills();
};

async function handleSkillFileInput(files) {
  for (const file of files) {
    const content = await file.text();
    const r = await fetch('/api/desk/skills', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name: file.name, content }),
    });
    if (r.ok) {
      const saved = await r.json();
      STATE.pendingSkills.push(saved);
    }
  }
  renderPendingSkills();
}

function renderOrchestrationCard(msg, run) {
  const isReady = run.stage === 'ready';
  const stageLabels = {
    proposal: 'Permission Required',
    downloading: 'Downloading from GitHub',
    running: 'Running via /agents',
    merging: 'Merging Outputs',
    ready: 'Merged & Ready',
    cancelled: 'Cancelled',
    error: 'Error',
  };
  const badgeText =
    run.stage === 'proposal' && !run.needs_download_permission
      ? 'Ready in /agents · Confirm Run'
      : stageLabels[run.stage] || run.stage;

  const missingList = (run.missing_agents || []).map((m) => `<code>/agents/${esc(m)}</code>`).join(', ');
  const skillNames = (run.skills || []).map((s) => `<code>${esc(s.name)}</code>`).join(', ');

  let permissionHtml = '';
  if (run.stage === 'proposal') {
    if (run.needs_download_permission) {
      permissionHtml = `
        <div class="perm-banner">
          <b>GitHub Download Permission Needed:</b> Mosh Brain selected <b>${run.agents.length} agent(s)</b>${skillNames ? ` + skill(s) ${skillNames}` : ''}.
          Missing from your local <code>/agents</code> folder: ${missingList}.<br/>
          Grant permission to download them from <code>github.com/Nour-yahyaoui/mosh-workforce</code> into <code>/agents</code> and execute them one by one via <code>${esc(run.gateway_url)}</code>?
          <div class="row" style="margin-top:10px">
            <button class="btn" onclick="approveRun('${esc(msg.chatId || STATE.activeChatId)}', '${esc(run.id)}')">${ICONS['check'] || ''} Permit Download &amp; Run</button>
            <button class="btn danger" onclick="cancelRun('${esc(msg.chatId || STATE.activeChatId)}', '${esc(run.id)}')">Cancel</button>
          </div>
        </div>`;
    } else {
      permissionHtml = `
        <div class="perm-banner ready-local">
          All <b>${run.agents.length} selected agent(s)</b> already exist in local <code>/agents</code>.
          Each agent will run sequentially and send requests solely to <code>${esc(run.gateway_url)}</code> with saved local memory${skillNames ? ` + skill(s) ${skillNames}` : ''}.
          <div class="row" style="margin-top:10px">
            <button class="btn" onclick="approveRun('${esc(msg.chatId || STATE.activeChatId)}', '${esc(run.id)}')">${ICONS['play'] || ''} Run Agents One by One</button>
            <button class="btn danger" onclick="cancelRun('${esc(msg.chatId || STATE.activeChatId)}', '${esc(run.id)}')">Cancel</button>
          </div>
        </div>`;
    }
  }

  const agentCards = (run.agents || [])
    .map((ag, idx) => {
      const mechs = (ag.mechanics || [])
        .map((m) => `<span class="mech-pill ${ag.active_phase === m.phase ? 'active' : ''}">${esc(m.phase)}</span>`)
        .join('');
      const locBadge = ag.installed_now
        ? `<span class="tag ok">/agents/${esc(ag.id)} ✓</span>`
        : `<span class="tag warn">GitHub ↓</span>`;
      return `
        <div class="orch-agent-box ${esc(ag.status)}">
          <div class="orch-agent-top">
            <span>${idx + 1}. ${ag.status === 'done' ? '✓ ' : ''}${esc(ag.name)}</span>
            <span style="margin-left:auto">${locBadge}</span>
          </div>
          <div class="orch-agent-task">${esc(ag.task)}</div>
          <div class="orch-mechanics">${mechs}</div>
        </div>`;
    })
    .join('');

  const logsHtml =
    (run.logs || []).length > 0
      ? `<div class="build-log">${run.logs
          .map(
            (l) =>
              `<div class="log-line log-${esc(l.kind)}"><span class="log-kind">${esc(l.stage)}</span><span>${esc(l.text)}</span></div>`
          )
          .join('')}</div>`
      : '';

  const agentAccordions = (run.agents || [])
    .filter((ag) => ag.output && ag.output.trim())
    .map(
      (ag, idx) => `
      <details class="agent-output-acc" ${idx === run.agents.length - 1 ? 'open' : ''}>
        <summary>
          <span class="tag accent">Step ${idx + 1}</span>
          <span>${esc(ag.name)} (<code>/agents/${esc(ag.id)}</code> → <code>POST /agents</code>)</span>
        </summary>
        <div class="acc-body">${renderMarkdown(ag.output)}</div>
      </details>`
    )
    .join('');

  const htmlArtifact = (run.artifacts || []).find((a) => a.lang === 'html');
  const artifactsHtml =
    (run.artifacts || []).length > 0
      ? `<div class="artifacts-bar">
          <b style="font-size:12px">Merged Workspace Files:</b>
          ${run.artifacts
            .map(
              (a) =>
                `<button class="btn sm ghost" onclick="openArtifactInFiles('workspace:${esc(a.name)}')">${ICONS['file-text'] || ''} ${esc(a.name)}</button>`
            )
            .join('')}
          ${
            htmlArtifact
              ? `<button class="btn sm" onclick="toggleHtmlPreview('${esc(run.id)}', 'workspace:${esc(htmlArtifact.name)}')">${ICONS['eye'] || ''} Live Shop / UI Preview</button>`
              : ''
          }
        </div>
        <div id="preview-slot-${esc(run.id)}"></div>`
      : '';

  return `
    <div class="orch-card" id="orch-${esc(run.id)}">
      <div class="orch-head">
        <div class="orch-head-top">
          <span class="stage-badge stage-${esc(run.stage)}">${isReady ? '✓ ' : ''}${esc(badgeText)}</span>
          <span class="tag accent">Gateway: POST /agents</span>
          ${(run.skills || []).length ? `<span class="tag ok">${run.skills.length} skill(s)</span>` : ''}
          <span class="tag" style="margin-left:auto;font-family:var(--mono)">${run.progress || 0}%</span>
        </div>
        <div class="progress"><div class="progress-bar" style="width:${run.progress || 0}%"></div></div>
      </div>

      <div class="svg-topology-wrap">
        ${renderIntegrationSvg(run)}
      </div>

      <div class="orch-body">
        <div class="orch-plan-grid">${agentCards}</div>
        ${permissionHtml}
        ${logsHtml}
        ${artifactsHtml}
        ${agentAccordions}
      </div>
    </div>`;
}

window.toggleHtmlPreview = async function(runId, fileKey) {
  const slot = $('preview-slot-' + runId);
  if (!slot) return;
  if (slot.innerHTML.trim()) {
    slot.innerHTML = '';
    return;
  }
  const r = await fetch('/api/desk/local-file?key=' + encodeURIComponent(fileKey));
  if (!r.ok) return;
  const j = await r.json();
  const iframe = document.createElement('iframe');
  iframe.className = 'artifact-preview-frame';
  iframe.setAttribute('sandbox', 'allow-scripts');
  iframe.srcdoc = j.content || '';
  slot.appendChild(iframe);
};

window.openArtifactInFiles = async function(fileKey) {
  switchTab('files');
  await loadFilesTab(fileKey);
};

let renderedChatId = null;
let deferredConversationPaint = false;
document.addEventListener('selectionchange', () => {
  if (deferredConversationPaint && window.getSelection()?.isCollapsed) {
    deferredConversationPaint = false;
    renderActiveChat();
  }
});
function renderActiveChat(forceLatest = false) {
  const chat = STATE.chats.find((c) => c.id === STATE.activeChatId);
  $('chat-header-title').textContent = chat ? chat.title || 'New chat' : 'Mosh Desk';
  $('chat-header-sub').textContent = chat ? `${chatDisplayMessages(chat).length} turns · ${document.documentElement.dataset.workspaceHost==='brain'?'hosted':'local'} memory` : '';
  $('mobile-list-btn').title = chat?.title ? 'Chat history · ' + chat.title : 'Chat history';
  updateStreamToolbar();

  const box = $('messages');
  const previousScroll = box.scrollTop;
  const followLatest = forceLatest || renderedChatId !== chat?.id || box.scrollHeight - box.scrollTop - box.clientHeight < 80;
  renderedChatId = chat?.id || null;
  const isHome = !chat || !chatDisplayMessages(chat).length;
  document.querySelector('.main').classList.toggle('conversation-active', !isHome);
  document.querySelector('.chat-main').classList.toggle('is-home', isHome);
  $('chat-input').placeholder = isHome ? 'Ask mosh anything...' : 'Message mosh…';
  if (isHome) {
    box.innerHTML = '';
    $('latest-message-notice').hidden=true;
    return;
  }

  const markup = chatDisplayMessages(chat)
    .map((m, messageIndex) => {
      const skillBadges = (m.skills || [])
        .map((s) => `<span class="skill-chip">${ICONS['file-text'] || ''} ${esc(s.name)}</span>`)
        .join('');
      if (m.run) {
        return `
          <div class="msg assistant" id="msg-${m.id}">
            <div class="msg-meta">
              <span class="role-pill">MOSH-DESK · ORCHESTRATOR</span>
              <span>${fmtTime(m.ts)}</span>
            </div>
            ${renderOrchestrationCard({ chatId: chat.id, id: m.id }, m.run)}
          </div>`;
      }
      const live = liveStreams.get(chat.id + ':' + m.id);
      const displayedText = live ? live.visible : m.text;
      const isUser = m.role === 'user';
      const copyBtn = m.text && !String(m.id).startsWith('pending-')
        ? `<div class="message-actions"><button type="button" class="msg-copy-btn" data-copy-message="${messageIndex}" aria-label="${isUser ? 'Copy message' : 'Copy response'}">${ICONS['copy'] || ''} ${isUser ? 'Copy message' : 'Copy response'}</button></div>`
        : '';
      const bodyHtml =
        m.status === 'streaming' && !displayedText
          ? '<div class="bubble work-placeholder"><div class="typing" aria-hidden="true"><span></span><span></span><span></span></div><span>Thinking · preparing a response…</span><div class="work-skeleton" aria-hidden="true"><i></i><i></i><i></i></div></div>'
          : isUser
            ? `<div class="bubble">${esc(m.text)}</div>`
            : `<div class="bubble">${renderMarkdown(displayedText)}</div>`;
      return `
        <div class="msg ${isUser ? 'user' : 'assistant'}" id="msg-${m.id}" aria-busy="${m.status === 'streaming'}">
          <div class="msg-meta">
            <span class="role-pill">${esc(m.author || (isUser ? 'YOU' : 'MOSH BRAIN'))}</span>
            <span>${fmtTime(m.ts)}</span>${m.status === 'sending' ? '<span class="delivery-state">Sending…</span>' : m.role === 'user' && m.status === 'error' ? '<span class="delivery-state">Not confirmed</span>' : ''}
          </div>
          ${skillBadges ? `<div class="skill-chips">${skillBadges}</div>` : ''}
          ${!isUser && m.status === 'streaming' ? '<div class="message-work-state"><span class="work-orbit" aria-hidden="true"></span> In progress · ' + (displayedText ? 'working / writing' : 'thinking') + '</div>' : m.interaction?.outcome === 'success' ? '<div class="message-work-state work-success">✓ SQL transaction committed</div>' : m.status === 'error' ? '<div class="message-work-state work-error">! Needs attention</div>' : ''}
          ${bodyHtml}
          ${renderNeonChatInteraction(m, chat)}
          ${copyBtn}
        </div>`;
    })
    .join('');

  // Reconcile only changed turns: earlier messages, selections and copy controls
  // are not torn down on every streamed token.
  const template = document.createElement('template');
  template.innerHTML = markup;
  const nextIds = new Set([...template.content.children].map((node) => node.id));
  [...box.children].forEach((node) => { if (!nextIds.has(node.id)) node.remove(); });
  [...template.content.children].forEach((next, index) => {
    const previous = [...box.children].find((node) => node.id === next.id);
    if (!previous) box.insertBefore(next, box.children[index] || null);
    else if (!previous.isEqualNode(next)) {
      const selection = window.getSelection();
      if (selection && !selection.isCollapsed && (previous.contains(selection.anchorNode) || previous.contains(selection.focusNode))) {
        deferredConversationPaint = true;
        return;
      }
      const offsets = [...previous.querySelectorAll('pre')].map((pre) => pre.scrollLeft);
      const focused = [...previous.querySelectorAll('button')].indexOf(document.activeElement);
      previous.replaceWith(next);
      next.querySelectorAll('pre').forEach((pre, i) => { pre.scrollLeft = offsets[i] || 0; });
      if (focused >= 0) next.querySelectorAll('button')[focused]?.focus({ preventScroll: true });
    }
  });
  requestAnimationFrame(() => {
    box.scrollTop = followLatest ? box.scrollHeight : previousScroll;
    updateLatestPrompt();
  });
}

window.useQuickPrompt = function(text) {
  $('chat-input').value = text;
  resizeChatInput();
  $('chat-input').focus();
};

// Pending turns are UI-only until the server acknowledges them. They survive
// state refreshes, but never enter browser storage or a model prompt twice.
const pendingTurns = new Map();
function chatDisplayMessages(chat) {
  const pending=pendingTurns.get(chat.id);
  if (!pending) return chat.messages;
  const acknowledged=chat.messages.findIndex((m)=>m.role==='user' && m.text===pending.text && !pending.before.has(m.id));
  // A state refresh may race the /send acknowledgement. Never duplicate the
  // server's accepted turn or its newly-created response in that interval.
  const replied=acknowledged>=0 && chat.messages.slice(acknowledged+1).some((m)=>m.role==='assistant');
  return [...chat.messages,...(acknowledged>=0?[]:[pending.user]),...(replied?[]:[pending.assistant])];
}
async function sendMessage() {
  const input=$('chat-input'),text=input.value.trim();
  if (!text || STATE.busy) return;
  if (/postgres(?:ql)?:\/\//i.test(text)) {input.value='';notify('Never paste a database URL in chat. Use the private Neon connection input.');return;}
  if (text==='/start-wall') {input.value='';resizeChatInput();await openWall();return;}
  // No network await before the input clears and the user's turn appears.
  STATE.busy=true;$('send-btn').disabled=true;
  const skills=[...STATE.pendingSkills],skillIds=skills.map((skill)=>skill.id);
  input.value='';input.style.height='';STATE.pendingSkills=[];renderPendingSkills();
  let chatId=STATE.activeChatId,temporary=!!STATE.activeChatId?.startsWith('pending-chat-'),sendFailed=false,accepted=false;
  if (!chatId) {
    chatId='pending-chat-'+crypto.randomUUID();temporary=true;
    STATE.chats.unshift({id:chatId,title:text.slice(0,60),messages:[],session_id:''});
    STATE.activeChatId=chatId;
  }
  const chat=STATE.chats.find((c)=>c.id===chatId);
  const turnId='pending-'+crypto.randomUUID();
  const pending={text,before:new Set(chat.messages.map((m)=>m.id)),
    user:{id:turnId,role:'user',author:'YOU',text,status:'sending',ts:Date.now(),skills},
    assistant:{id:turnId+'-reply',role:'assistant',author:'Mosh',text:'',status:'streaming',ts:Date.now(),skills:[]}};
  pendingTurns.set(chatId,pending);resetLatestPrompt(chatId);
  beginChatWork(chatId,'Sending your message — preparing a response…');
  switchTab('chat');renderChatList();renderActiveChat(true);jumpToLatest();
  try {
    if (temporary) {
      const response=await fetch('/api/desk/chats',{method:'POST'});
      const created=await response.json();
      if (!response.ok) throw new Error(created.error||'Could not create the conversation');
      const oldId=chatId;chatId=created.id;
      STATE.chats=STATE.chats.filter((c)=>c.id!==oldId && c.id!==chatId);STATE.chats.unshift(created);
      if (STATE.activeChatId===oldId) STATE.activeChatId=chatId;
      pendingTurns.delete(oldId);pendingTurns.set(chatId,pending);
      const work=chatWork.get(oldId);chatWork.delete(oldId);if(work)chatWork.set(chatId,work);
      latestPrompts.delete(oldId);resetLatestPrompt(chatId);
      renderChatList();renderActiveChat();
    }
    const response=await fetch(`/api/desk/chats/${encodeURIComponent(chatId)}/send`,{
      method:'POST',headers:{'Content-Type':'application/json','X-Mosh-Neon-Intent':'user-granted'},
      body:JSON.stringify({message:text,skill_ids:skillIds}),
    });
    const data=await response.json();
    if (!response.ok) throw new Error(data.error||'Could not send your message');
    accepted=true;pendingTurns.delete(chatId);
    if (data.chat) {
      const index=STATE.chats.findIndex((c)=>c.id===chatId);
      if(index>=0) STATE.chats[index]=data.chat;else STATE.chats.unshift(data.chat);
    }
    renderChatList();renderActiveChat();
    if(data.mode==='neon' && data.neon_plan)await runNeonPlan(chatId,text);
    if(data.mode==='chat' && data.assistant_msg_id)await streamDirectBrainChat(chatId,data.assistant_msg_id,text,skillIds);
  } catch(error) {
    sendFailed=true;
    if (!accepted) {
      pending.user.status='error';pending.assistant.status='error';
      pending.assistant.text='Delivery was not confirmed. '+error.message+' Check the conversation before sending again; it may already have reached the server.';
      if(!input.value) {input.value=text;resizeChatInput();STATE.pendingSkills=skills;renderPendingSkills();}
    }
    notify('Message needs attention: '+error.message);renderActiveChat();
  } finally {
    STATE.busy=false;$('send-btn').disabled=false;
    finishChatWork(chatId,sendFailed||!!chatWork.get(chatId)?.failed);
    await fetchDeskState().catch(()=>{});
  }
}

async function streamDirectBrainChat(chatId, assistantMsgId, message, skillIds) {
  const resp = await fetch(`/api/desk/chats/${encodeURIComponent(chatId)}/stream`, {
    method: 'POST', headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      assistant_msg_id: assistantMsgId, message, skill_ids: skillIds,
      role: tierSelected() ? 'coding' : 'thinking',
    }),
  });
  if (!resp.ok || !resp.body) throw new Error('Chat HTTP ' + resp.status);
  const reader = resp.body.getReader();
  const decoder = new TextDecoder();
  const chat = STATE.chats.find((c) => c.id === chatId);
  const msg = chat?.messages.find((m) => m.id === assistantMsgId);
  if (!msg) { await reader.cancel(); reader.releaseLock(); throw new Error('Chat message no longer exists'); }
  const key = chatId + ':' + assistantMsgId;
  const entry = { chatId, visible: msg.text || '', networkDone: false, presenter: null };
  entry.presenter = createStreamPresenter((visible) => {
    entry.visible = visible;
    if (STATE.activeChatId === chatId) renderActiveChat();
  }, presentationRate, msg.text || '');
  liveStreams.set(key, entry);
  updateStreamToolbar();
  let buffer = '', terminal = false, failed = false;
  beginChatWork(chatId,'Thinking — waiting for the first response…');
  const consume = (frame) => {
    const data = frame.split(/\r?\n/).filter((line) => line.startsWith('data:')).map((line) => line.slice(5).trimStart()).join('\n');
    if (!data) return; // comments/heartbeats
    const event = JSON.parse(data);
    if (event.type === 'word') {
      const text = String(event.word || '');
      msg.text = (msg.text || '') + text;
      entry.presenter.push(text);
    } else if (event.type === 'done') terminal = true;
    else if (event.type === 'error') throw new Error(event.error || 'Chat error');
  };
  try {
    while (!terminal) {
      const { done, value } = await reader.read();
      buffer += done ? decoder.decode() : decoder.decode(value, { stream: true });
      let match;
      while (!terminal && (match = /\r?\n\r?\n/.exec(buffer))) {
        const frame = buffer.slice(0, match.index);
        buffer = buffer.slice(match.index + match[0].length);
        consume(frame);
      }
      if (done) {
        if (!terminal && buffer.trim()) consume(buffer);
        if (!terminal) throw new Error('Connection closed before completion. Ask Mosh to continue.');
        break;
      }
    }
  } catch (error) {
    failed = true;
    const warning = '\n\n⚠ ' + error.message;
    msg.text = (msg.text || '') + warning;
    entry.presenter.push(warning);
  } finally {
    entry.networkDone = true;
    updateStreamToolbar();
    // Never slow reading the network; the bounded visual tail drains separately.
    await reader.cancel().catch(() => {});
    reader.releaseLock();
    await entry.presenter.finish();
    msg.status = failed ? 'error' : 'done';
    liveStreams.delete(key);
    finishChatWork(chatId,failed);
    if (STATE.activeChatId === chatId) renderActiveChat();
    updateStreamToolbar();
  }
}

window.approveRun = async function(chatId, runId) {
  if (STATE.busy) return;
  STATE.busy = true;
  resetLatestPrompt(chatId);
  let runFailed=false, runTerminal=false;beginChatWork(chatId,'Executing approved agent workflow…');
  try {
    const resp = await fetch(`/api/desk/runs/${encodeURIComponent(runId)}/execute`, { method: 'POST' });
    if (!resp.ok || !resp.body) throw new Error('HTTP ' + resp.status);
    const reader = resp.body.getReader();
    const dec = new TextDecoder();
    let buf = '';
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      buf += dec.decode(value, { stream: true });
      let idx;
      while ((idx = buf.indexOf('\n\n')) >= 0) {
        const raw = buf.slice(0, idx);
        buf = buf.slice(idx + 2);
        const line = raw.split('\n').find((l) => l.startsWith('data: '));
        if (!line) continue;
        let ev;
        try { ev = JSON.parse(line.slice(6)); } catch { continue; }
        if (ev.run) {
          if (['ready','error','cancelled'].includes(ev.run.stage)) {runTerminal=true;runFailed=ev.run.stage!=='ready';}
          const chat = STATE.chats.find((c) => c.id === chatId);
          const m = chat?.messages.find((x) => x.run && x.run.id === runId);
          if (m) {
            m.run = ev.run;
            renderActiveChat();
          }
        }
      }
    }
    if (!runTerminal) throw new Error('Workflow stream ended before a confirmed result. Check the run before retrying.');
  } catch (e) {
    runFailed=true;notify('Execution error: ' + e.message);
  } finally {
    STATE.busy = false;
    finishChatWork(chatId,runFailed);
    fetchDeskState();
  }
};

window.cancelRun = async function(chatId, runId) {
  const r = await fetch(`/api/desk/runs/${encodeURIComponent(runId)}/cancel`, { method: 'POST' });
  if (r.ok) {
    const j = await r.json();
    const chat = STATE.chats.find((c) => c.id === chatId);
    const m = chat?.messages.find((x) => x.run && x.run.id === runId);
    if (m && j.run) m.run = j.run;
    renderActiveChat();
    fetchDeskState();
  }
};

// ---- Agents Tab (Local /agents + Remote Brain Workforce) ------------------

function renderLocalAgentsGrid() {
  const grid = $('local-agents-grid');
  if (!grid) return;
  grid.innerHTML = (STATE.localAgents || [])
    .map(
      (a) => `
      <div class="wf-card">
        <div class="row" style="margin-bottom:4px">
          <span class="wf-name">${esc(a.manifest.name)}</span>
          <span class="tag ${a.installed ? 'ok' : 'warn'}" style="margin-left:auto">${a.installed ? '/agents ✓' : 'Not downloaded'}</span>
        </div>
        <div class="wf-role">${esc(a.manifest.role)} · gateway: ${esc(a.manifest.gateway)}</div>
        <div class="wf-desc">${esc(a.manifest.description)}</div>
        <div class="row" style="margin-top:8px">
          ${
            a.manifest.id === 'neon_db'
              ? `<button class="btn ghost" onclick="startNeonConversation()">Discuss database in chat</button>`
              : a.installed
              ? `<button class="btn sm danger" onclick="uninstallLocalAgent('${esc(a.manifest.id)}')">Remove from /agents</button>`
              : `<button class="btn sm" onclick="installLocalAgent('${esc(a.manifest.id)}')">Download from GitHub</button>`
          }
        </div>
      </div>`
    )
    .join('');
}

window.installLocalAgent = async function(id, approved = false) {
  if (!approved && !confirm(`Download ${id} from GitHub into your local /agents directory?`)) return false;
  try {
    const response = await fetch(`/api/desk/local-agents/${encodeURIComponent(id)}/install`, { method: 'POST' });
    if (!response.ok) throw new Error('Agent download failed. Please try again.');
    await fetchDeskState();
    notify('Agent added to your workspace.');
    return true;
  } catch (error) { notify(error.message); return false; }
};

window.uninstallLocalAgent = async function(id) {
  await fetch(`/api/desk/local-agents/${encodeURIComponent(id)}`, { method: 'DELETE' });
  await fetchDeskState();
};

async function loadAgentsTab() {
  renderLocalAgentsGrid();
  try {
    const r = await fetch('/api/desk/brain-proxy/status');
    const s = await r.json();
    if (s && s.agents) {
      $('ag-sup-status').textContent = s.agents.support?.enabled ? 'ONLINE' : 'OFFLINE';
      $('ag-res-status').textContent = s.agents.research?.enabled ? 'ONLINE' : 'OFFLINE';
      $('ag-res-queries').textContent = s.agents.research?.queries ?? 0;
    }
  } catch {}
}

window.runResearchTest = async function() {
  const topic = $('res-topic').value.trim();
  if (!topic) return;
  const out = $('res-reply');
  out.textContent = 'Compiling research report via Mosh Brain…';
  out.className = 'reply';
  const r = await fetch('/api/desk/brain-proxy/research', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ topic, focus: $('res-focus').value.trim(), depth: $('res-depth').value }),
  });
  const j = await r.json();
  out.innerHTML = j.error ? `⚠ ${esc(j.error)}` : renderMarkdown(j.report || '');
};

// ---- Tools Tab ------------------------------------------------------------

let REMOTE_TOOLS = [];
let SELECTED_TOOL = null;

async function loadToolsTab() {
  try {
    const r = await fetch('/api/desk/brain-proxy/tools');
    const j = await r.json();
    REMOTE_TOOLS = j.tools || [];
    $('tools-list').innerHTML = REMOTE_TOOLS.map(
      (t) => `
      <button class="list-item ${SELECTED_TOOL?.id === t.id ? 'active' : ''}" onclick="pickTool('${esc(t.id)}')">
        <div class="li-head"><span class="li-name">${esc(t.name)}</span><span class="li-cat">${esc(t.category)}</span></div>
        <div class="li-desc">${esc(t.description)}</div>
      </button>`
    ).join('');
  } catch (e) {
    $('tools-list').innerHTML = `<div class="chat-list-empty">⚠ ${esc(e.message)}</div>`;
  }
}

window.pickTool = function(id) {
  SELECTED_TOOL = REMOTE_TOOLS.find((t) => t.id === id) || null;
  if (!SELECTED_TOOL) return;
  $('tool-sel-name').textContent = SELECTED_TOOL.name;
  $('tool-sel-desc').textContent = SELECTED_TOOL.description;
  $('tool-args').value = {
    text_stats: '{"text":"Mosh Desk connects local /agents to Mosh Brain."}',
    json_tool: '{"json":"{\\"desk\\":true,\\"agents\\":[\\"coder\\",\\"ui_builder\\"]}","mode":"pretty"}',
    markdown_strip: '{"markdown":"# Mosh Desk\\n\\n**Rust** local agent orchestrator."}',
    slugify: '{"text":"Mosh Desk — Local Agent OS!","sep":"-"}',
    case_convert: '{"text":"hello mosh desk","to":"snake"}',
    base64_codec: '{"data":"Mosh Desk","mode":"encode"}',
  }[id] || '{}';
  loadToolsTab();
};

window.invokeSelectedTool = async function() {
  if (!SELECTED_TOOL) return;
  let args = {};
  try { args = JSON.parse($('tool-args').value || '{}'); }
  catch (e) { $('tool-out').textContent = '⚠ Invalid JSON: ' + e.message; return; }
  $('tool-out').textContent = 'Running…';
  const r = await fetch('/api/desk/brain-proxy/tools/' + encodeURIComponent(SELECTED_TOOL.id), {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(args),
  });
  const j = await r.json();
  $('tool-out').textContent = j.error ? '⚠ ' + j.error : JSON.stringify(j.result, null, 2);
};

// ---- Files & Workspace Artifacts Tab --------------------------------------

// Project creation is explicit, local-only, and separate from artifact browsing.
async function loadProjectWorkspace() {
  const id=STATE.activeChatId, button=$('create-project-btn'), status=$('project-workspace-status');
  const hosted=document.documentElement.dataset.workspaceHost==='brain';
  button.hidden=hosted;button.disabled=true;button.textContent='Create project folder';
  status.textContent=hosted?'Project folders are local-desk only for now.':!id||id.startsWith('pending-chat-')?'Select an existing chat first.':'Checking this chat’s project…';
  if(hosted || !id || id.startsWith('pending-chat-'))return;
  try {
    const response=await fetch('/api/desk/chats/'+encodeURIComponent(id)+'/workspace');
    const data=await response.json();
    if(STATE.activeChatId!==id)return;
    if(!response.ok)throw new Error(data.error||'Could not inspect project');
    status.textContent=data.workspace?'Project '+data.workspace.id+' · '+data.workspace.root:'No project folder linked. Creation needs your confirmation. Existing chat artifacts stay separate.';
    button.disabled=!!data.workspace;button.textContent=data.workspace?'Project folder ready':'Create project folder';
  }catch(error){status.textContent=error.message;}
}
$('create-project-btn').addEventListener('click',async()=>{
  const id=STATE.activeChatId;
  if(!id || id.startsWith('pending-chat-') || !confirm('Create a project folder for this chat inside private mosh-desk storage? No project files will be read or edited; no commands will run.'))return;
  $('create-project-btn').disabled=true;
  try {
    const response=await fetch('/api/desk/chats/'+encodeURIComponent(id)+'/workspace',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({approved:true})});
    const data=await response.json();if(!response.ok)throw new Error(data.error||'Could not create project');
    await loadProjectWorkspace();
  }catch(error){$('project-workspace-status').textContent=error.message;$('create-project-btn').disabled=false;}
});
async function loadFilesTab(autoOpenKey) {
  loadProjectWorkspace();
  const r = await fetch('/api/desk/all-files');
  const j = await r.json();
  const items = j.files || [];
  $('files-list').innerHTML = items.length
    ? items
        .map(
          (f) => `
        <button class="list-item" onclick="openAnyFile('${esc(f)}')">
          <div class="li-head"><span class="li-name">${esc(f)}</span></div>
        </button>`
        )
        .join('')
    : '<div class="chat-list-empty">No files yet. Upload a skill or run a build in Chat!</div>';
  if (autoOpenKey) openAnyFile(autoOpenKey);
}

window.openAnyFile = async function(key) {
  $('file-title').textContent = key;
  const view = $('file-content');
  view.textContent = 'Loading…';
  view.className = 'reply';
  if (key.startsWith('workspace:') || key.startsWith('skill:')) {
    const r = await fetch('/api/desk/local-file?key=' + encodeURIComponent(key));
    const j = await r.json();
    view.textContent = j.content || j.error || '';
  } else {
    const name = key.replace(/^brain:/, '');
    const r = await fetch('/api/desk/brain-proxy/file?name=' + encodeURIComponent(name));
    const j = await r.json();
    view.textContent = j.content || j.error || '';
  }
};

// ---- Activity & Usage & Settings ------------------------------------------

function renderActivityView() {
  const filter = ($('act-filter')?.value || '').trim().toLowerCase();
  const rows = (STATE.activity || []).filter(
    (a) =>
      !filter ||
      a.action.toLowerCase().includes(filter) ||
      a.target.toLowerCase().includes(filter) ||
      a.summary.toLowerCase().includes(filter)
  );
  $('act-tbody').innerHTML = rows.length
    ? rows
        .map(
          (a) => `
        <tr>
          <td class="ts">${fmtDateTime(a.ts)}</td>
          <td class="user">${esc(a.user)}</td>
          <td class="action">${esc(a.action)}</td>
          <td><span class="tag">${esc(a.target)}</span></td>
          <td>${esc(a.summary)}</td>
        </tr>`
        )
        .join('')
    : '<tr><td colspan="5" style="text-align:center;color:var(--faint);padding:24px">No activity recorded yet.</td></tr>';
}

function renderUsageView() {
  const u = STATE.usage || {};
  const stats = [
    ['Chats sent', u.chats_sent || 0],
    ['Words received', u.words_received || 0],
    ['Plans proposed', u.integrations_proposed || 0],
    ['Plans approved', u.integrations_approved || 0],
    ['/agents gateway calls', u.gateway_calls || 0],
    ['Skills uploaded', u.skills_uploaded || 0],
    ['Mechanics steps', u.pipeline_steps || 0],
    ['Installed in /agents', (STATE.localAgents || []).filter((x) => x.installed).length],
  ];
  $('usage-stats').innerHTML = stats
    .map(([k, v]) => `<div class="stat"><div class="k">${esc(k)}</div><div class="v">${esc(v)}</div></div>`)
    .join('');
}

function hydrateSettingsView() {
  $('set-brain-url').value = STATE.brain_url || '';
  $('set-user').value = STATE.user || 'local';
  $('set-token').value = STATE.token || '';
}

window.saveDeskSettings = async function() {
  const r = await fetch('/api/desk/config', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      brain_url: $('set-brain-url').value.trim(),
      user: $('set-user').value.trim(),
      token: $('set-token').value.trim(),
    }),
  });
  if (r.ok) {
    await fetchDeskState();
    await checkBrainHealth();
    $('set-saved-msg').textContent = 'Saved & verified ✓';
    setTimeout(() => { $('set-saved-msg').textContent = ''; }, 2000);
  }
};

// Theme selection never re-renders a page or touches chat state.
const systemTheme = window.matchMedia('(prefers-color-scheme: light)');
let themePreference = 'system';
try { themePreference = localStorage.getItem('mosh-desk-theme') || 'system'; } catch {}
if (!['light', 'dark', 'system'].includes(themePreference)) themePreference = 'system';
function applyTheme(preference, persist = true) {
  themePreference = preference;
  document.documentElement.dataset.theme = preference === 'system' ? (systemTheme.matches ? 'light' : 'dark') : preference;
  document.querySelectorAll('[data-theme-choice]').forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.themeChoice === preference)));
  if (persist) { try { localStorage.setItem('mosh-desk-theme', preference); } catch {} }
}
systemTheme.addEventListener('change', () => { if (themePreference === 'system') applyTheme('system', false); });
window.addEventListener('storage', (event) => {
  if (event.key === 'mosh-desk-theme') applyTheme(['light', 'dark'].includes(event.newValue) ? event.newValue : 'system', false);
});
applyTheme(themePreference, false);
if(document.documentElement.dataset.workspaceHost==='brain'){
  const note=document.createElement('p');note.className='hosted-workspace-note';
  note.textContent='Mosh online · Files, skills, agents and database connections run in your private workspace on the server—not on this computer. A persistent server disk is required to retain them across redeploys.';
  document.querySelector('#view-settings .settings-layout').prepend(note);
  document.querySelector('.neon-saved-options').hidden=true;
  $('hosted-agents-note').textContent='Agents run in your private workspace on this server, not on your computer. We always ask before downloading anything from GitHub.';
}

let noticeTimer;
function notify(message) {
  $('desk-notice').textContent = message;
  $('desk-notice').hidden = false;
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => { $('desk-notice').hidden = true; }, 5000);
}
function goHome() {
  STATE.activeChatId = null;
  switchTab('chat');
  renderChatList();
  renderActiveChat();
  $('chat-input').focus();
}
window.openAgentPicker = function() {
  const choices = (STATE.localAgents || []).filter((agent) => !agent.installed);
  if (!choices.length) {
    switchTab('agents');
    notify('All available specialists are already in your workspace.');
    return;
  }
  $('agent-choice').innerHTML = choices.map((agent) => `<option value="${esc(agent.manifest.id)}">${esc(agent.manifest.name)}</option>`).join('');
  updateAgentDescription();
  $('agent-picker').showModal();
};
function updateAgentDescription() {
  const selected = STATE.localAgents.find((agent) => agent.manifest.id === $('agent-choice').value);
  $('agent-choice-description').textContent = selected?.manifest.description || '';
}

// ---- Boot -----------------------------------------------------------------

document.querySelectorAll('[data-tab]').forEach((btn) => {
  btn.addEventListener('click', () => btn.hasAttribute('data-home') ? goHome() : switchTab(btn.dataset.tab));
});
$('stream-speed').value = streamSpeed;
$('stream-speed').addEventListener('change', () => {
  streamSpeed = $('stream-speed').value;
  try { localStorage.setItem('mosh-desk-stream-speed', streamSpeed); } catch {}
  if (streamSpeed === 'instant') liveStreams.forEach((entry) => entry.presenter.flush());
});
$('reveal-now-btn').addEventListener('click', () => {
  [...liveStreams.values()].filter((entry) => entry.chatId === STATE.activeChatId).forEach((entry) => entry.presenter.flush());
});
$('jump-latest-btn').addEventListener('click', jumpToLatest);
$('new-chat-btn').addEventListener('click', () => createNewChat().catch((e) => notify(e.message)));
$('header-new-chat-btn').addEventListener('click', () => createNewChat().catch((e) => notify(e.message)));
$('mobile-list-btn').addEventListener('click', () => toggleMobileChatList());
$('mobile-history-btn').addEventListener('click', () => toggleMobileChatList());
$('chat-overlay').addEventListener('click', () => toggleMobileChatList(false));
$('status-pill').addEventListener('click', checkBrainHealth);
$('send-btn').addEventListener('click', () => sendMessage().catch((e) => notify(e.message)));
$('chat-input').addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
    e.preventDefault();
    sendMessage().catch((e) => notify(e.message));
  }
});
function resizeChatInput() {
  const input = $('chat-input');
  input.style.height = '';
  if (!input.value) return;
  const limit = parseFloat(getComputedStyle(input).maxHeight) || 132;
  input.style.height = Math.min(input.scrollHeight, limit) + 'px';
}
$('chat-input').addEventListener('input', resizeChatInput);
$('messages').addEventListener('click', (event) => {
  const download=event.target.closest('[data-download-code]');
  if (download) {
    const language=download.dataset.downloadCode.toLowerCase();
    const extensions={sql:'sql',pgsql:'sql',postgres:'sql',postgresql:'sql',rust:'rs',rs:'rs',typescript:'ts',ts:'ts',tsx:'tsx',javascript:'js',js:'js',python:'py',json:'json',html:'html',css:'css',bash:'sh',sh:'sh',yaml:'yaml',toml:'toml'};
    const code=download.closest('.code-block').querySelector('code').textContent;
    const url=URL.createObjectURL(new Blob([code],{type:'text/plain;charset=utf-8'}));
    const link=document.createElement('a');link.href=url;link.download='mosh-code.'+(extensions[language]||'txt');
    document.body.appendChild(link);link.click();link.remove();setTimeout(()=>URL.revokeObjectURL(url),1000);
    notify('Code downloaded. Nothing was executed.');return;
  }
  const codeButton = event.target.closest('[data-copy-code]');
  if (codeButton) {
    copyChatContent(codeButton, codeButton.closest('.code-block').querySelector('code').textContent);
    return;
  }
  const messageButton = event.target.closest('[data-copy-message]');
  if (messageButton) {
    const chat = STATE.chats.find((item) => item.id === STATE.activeChatId);
    const message = chat?.messages[Number(messageButton.dataset.copyMessage)];
    if (message) copyChatContent(messageButton, message.text);
  }
});
$('skill-btn').addEventListener('click', () => $('skill-file-input').click());
$('skill-file-input').addEventListener('change', (e) => {
  if (e.target.files?.length) handleSkillFileInput(e.target.files);
  e.target.value = '';
});
$('act-filter').addEventListener('input', renderActivityView);
$('act-clear-btn').addEventListener('click', async () => {
  await fetch('/api/desk/activity/clear', { method: 'POST' });
  fetchDeskState();
});
$('usage-reset-btn').addEventListener('click', async () => {
  await fetch('/api/desk/usage/reset', { method: 'POST' });
  fetchDeskState();
});

document.querySelectorAll('[data-home]:not([data-tab])').forEach((button) => button.addEventListener('click', goHome));
document.querySelectorAll('[data-theme-choice]').forEach((button) => button.addEventListener('click', () => applyTheme(button.dataset.themeChoice)));
$('close-chats-btn').addEventListener('click', () => toggleMobileChatList(false));
$('create-agent-action').addEventListener('click', openAgentPicker);
$('agent-choice').addEventListener('change', updateAgentDescription);
$('close-agent-picker').addEventListener('click', () => $('agent-picker').close());
$('cancel-agent-picker').addEventListener('click', () => $('agent-picker').close());
$('confirm-agent-picker').addEventListener('click', async () => {
  const button = $('confirm-agent-picker');
  button.disabled = true;
  button.textContent = 'Downloading…';
  const installed = await installLocalAgent($('agent-choice').value, true);
  button.disabled = false;
  button.textContent = 'Download agent';
  if (installed) { $('agent-picker').close(); switchTab('agents'); }
});
document.addEventListener('keydown', (event) => {
  if (!$('chat-list').classList.contains('open')) return;
  if (event.key === 'Escape') { toggleMobileChatList(false); return; }
  if (event.key !== 'Tab') return;
  const focusable = [...$('chat-list').querySelectorAll('button, [href], [tabindex="0"]')];
  const first = focusable[0], last = focusable[focusable.length - 1];
  if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
  if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
});
// Labels for compact utility fields; visible labels are retained in Settings.
document.querySelectorAll('input:not([type="file"]), textarea, select').forEach((input) => {
  if (!input.getAttribute('aria-label') && !document.querySelector(`label[for="${input.id}"]`)) input.setAttribute('aria-label', input.placeholder || input.id.replaceAll('-', ' '));
});

// Drag & drop skill files directly onto the composer
const compWrap = $('composer-wrap');
compWrap.addEventListener('dragover', (e) => { e.preventDefault(); compWrap.style.borderColor = 'var(--accent)'; });
compWrap.addEventListener('dragleave', () => { compWrap.style.borderColor = ''; });
compWrap.addEventListener('drop', (e) => {
  e.preventDefault();
  compWrap.style.borderColor = '';
  if (e.dataTransfer?.files?.length) handleSkillFileInput(e.dataTransfer.files);
});

// ---- i18n (crates/mosh-i18n → ui.rs → index.html) --------------------------
// The catalogue arrives as `const I18N = {catalogue, direction}`; ui.rs builds it from the
// same tables the Rust API reads, so screen and crate cannot drift apart.
//
// **Derja has to be chosen, because no browser will ever ask for it.** A browser reports a
// primary subtag — "ar", "ar-TN", "fr" — and never a dialect name, so detection can reach
// Arabic but never Derja. The order is: `?lang=` in the URL, then the remembered choice, then
// what the browser implies. `ar-TN` stays Arabic on purpose: `Lang::from_tag` in mosh-i18n
// maps it the same way, and the screen and the crate must not disagree about a tag.
const UI_LANGUAGES = ['en', 'fr', 'ar', 'derja'];
const LANGUAGE_STORAGE_KEY = 'mosh-desk-language';

function storedLanguage() {
  try {
    const value = localStorage.getItem(LANGUAGE_STORAGE_KEY);
    return UI_LANGUAGES.includes(value) ? value : '';
  } catch {
    return '';
  }
}

function requestedLanguage() {
  try {
    return new URLSearchParams(location.search).get('lang') || '';
  } catch {
    return '';
  }
}

/// The language to render in: an explicit choice, else the tag the browser implies.
function uiLanguage(lang) {
  const candidate = lang ?? (requestedLanguage() || storedLanguage() || navigator.language);
  const base = String(candidate || 'en').split(/[-_]/)[0].toLowerCase();
  return UI_LANGUAGES.includes(base) ? base : 'en';
}

function uiText(key, lang) {
  const catalogue = I18N?.catalogue || {};
  const chosen = uiLanguage(lang);
  return catalogue[chosen]?.[key] ?? catalogue.en?.[key] ?? key;
}

function uiTextFmt(key, vars, lang) {
  let text = uiText(key, lang);
  for (const [name, value] of Object.entries(vars)) text = text.replaceAll(`{${name}}`, String(value));
  return text;
}

function uiDirection(lang) {
  return I18N?.direction?.[uiLanguage(lang)] || 'ltr';
}

/// Remember the choice and re-render the parts of the page that are translated so far.
function setUiLanguage(language) {
  if (!UI_LANGUAGES.includes(language)) return;
  try { localStorage.setItem(LANGUAGE_STORAGE_KEY, language); } catch {}
  const direction = uiDirection(language);
  document.documentElement.lang = language;
  document.documentElement.dir = direction;
  renderTierToggle(language);
  renderLanguagePicker(language);
}

/// The language control: four buttons that show which language is in force.
function renderLanguagePicker(language = uiLanguage()) {
  const picker = $('language-picker');
  if (!picker) return;
  for (const button of picker.querySelectorAll('button[data-language]')) {
    const chosen = button.dataset.language === language;
    button.setAttribute('aria-pressed', chosen ? 'true' : 'false');
    button.classList.toggle('active', chosen);
  }
  picker.dir = uiDirection(language);
}

document.addEventListener('click', (event) => {
  const button = event.target.closest?.('button[data-language]');
  if (button) setUiLanguage(button.dataset.language);
});

// Page-level direction matters as soon as the choice is known, not only inside the meter.
document.documentElement.lang = uiLanguage();
document.documentElement.dir = uiDirection();

// ---- Tier control ---------------------------------------------------------
// The message goes to "planning" or "coding". Coding is heavy work (code, diffs,
// refactors) and is metered per day; the meter is shown before it runs out, not after.
function tierSelected() {
  return $('tier-toggle')?.getAttribute('aria-pressed') === 'true';
}

function renderTierToggle(lang = uiLanguage()) {
  const toggle = $('tier-toggle'), label = $('tier-label');
  if (!toggle || !label) return;
  const coding = tierSelected();
  toggle.setAttribute('aria-pressed', coding ? 'true' : 'false');
  toggle.title = coding ? uiText('tier.heavy_title', lang) : uiText('tier.planning_title', lang);
  label.textContent = coding ? uiText('tier.coding_label', lang) : uiText('tier.planning_label', lang);
  label.dir = uiDirection(lang);
}

function renderTierMeter(quota, lang = uiLanguage()) {
  const wrap = $('tier-meter'), fill = $('tier-meter-fill'), text = $('tier-meter-text');
  if (!wrap || !fill || !text || !quota) return;
  wrap.hidden = false;
  fill.style.width = Math.max(0, Math.min(100, quota.percent_used || 0)) + '%';
  const left = quota.remaining ?? 0;
  text.textContent = left > 0
    ? uiTextFmt('tier.requests_left', { left, allowance: quota.allowance }, lang)
    : uiTextFmt('tier.no_requests_left', { resets_at: quota.resets_at }, lang);
  text.dir = uiDirection(lang);
  wrap.classList.toggle('spent', left <= 0);
}

async function loadQuota() {
  try {
    const response = await fetch('/api/desk/brain-proxy/quota', { signal: AbortSignal.timeout(10000) });
    if (!response.ok) return;
    const data = await response.json();
    if (data && data.quota) renderTierMeter(data.quota);
  } catch {
    // Quiet: the meter is a courtesy, and the brain stays the authority on the limit.
  }
}

fetchDeskState().catch(() => { renderActiveChat(); notify('Could not load your workspace. Check the connection in Settings.'); });
renderTierToggle();
$('tier-toggle')?.addEventListener('click', () => {
  const next = !tierSelected();
  $('tier-toggle').setAttribute('aria-pressed', next ? 'true' : 'false');
  renderTierToggle();
  renderLanguagePicker();
  if (next) loadQuota();
  notify(next ? uiText('tier.coding_on') : uiText('tier.planning_on'));
});
checkBrainHealth();
setInterval(checkBrainHealth, 30000);
loadQuota();
setInterval(loadQuota, 60000);
