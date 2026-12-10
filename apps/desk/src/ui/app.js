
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
// Display-only lexers. Escape every token; an unfinished string or comment is valid while the
// model is still streaming a code block, so nothing here may throw or drop text.
//
// One generic lexer driven by a per-language rules table: keywords, types, comments and strings
// are the only categories that matter for reading, and a table makes a new language a data change
// rather than a new function. HTML and CSS get their own small passes because their structure is
// not token-by-token — a tag is punctuation, an attribute is a name, a value is a string.
const LEXERS = {
  javascript: {
    keywords: 'as async await break case catch class const continue debugger default delete do else export extends finally for from function get if implements import in instanceof interface let new of return set static super switch this throw try typeof var void while with yield',
    types: 'any unknown string number boolean bigint symbol object Array Object Promise Map Set JSON Math Date RegExp Error Number String Boolean Function Record Partial Required Readonly Pick Omit',
    line: '//', block: ['/*', '*/'], quotes: '"\'`',
  },
  typescript: null,
  json: { keywords: 'true false null', types: '', line: '', block: null, quotes: '"' },
  rust: {
    keywords: 'as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while',
    types: 'bool char str String Vec Option Result Some None Ok Err Box usize isize u8 u16 u32 u64 u128 i8 i16 i32 i64 i128 f32 f64',
    line: '//', block: ['/*', '*/'], quotes: '"', raw: true,
  },
  python: {
    keywords: 'and as assert async await break class continue def del elif else except False finally for from global if import in is lambda None nonlocal not or pass raise return True try while with yield',
    types: 'int float str bool list dict set tuple bytes object type range len print',
    line: '#', block: null, quotes: '"\'',
  },
  bash: {
    keywords: 'if then else elif fi for while do done case esac function return local export echo cd exit set unset source',
    types: '', line: '#', block: null, quotes: '"\'',
  },
  sql: {
    keywords: 'SELECT FROM WHERE AS AND OR NOT NULL TRUE FALSE CREATE ALTER TABLE SCHEMA INDEX UNIQUE ON ADD COLUMN DEFAULT PRIMARY KEY FOREIGN REFERENCES CHECK CONSTRAINT IF EXISTS BEGIN COMMIT ROLLBACK INSERT INTO VALUES UPDATE SET DELETE DROP JOIN LEFT RIGHT INNER OUTER ORDER BY GROUP HAVING LIMIT OFFSET RETURNING DISTINCT WITH ASC DESC CASCADE',
    types: 'UUID TEXT VARCHAR CHAR BOOLEAN BOOL INTEGER INT BIGINT SMALLINT NUMERIC DECIMAL REAL DOUBLE PRECISION DATE TIMESTAMP TIMESTAMPTZ TIME JSON JSONB BYTEA SERIAL BIGSERIAL',
    line: '--', block: ['/*', '*/'], quotes: "'\"", sql: true,
  },
  toml: { keywords: 'true false', types: '', line: '#', block: null, quotes: '"' },
  yaml: { keywords: 'true false null yes no on off', types: '', line: '#', block: null, quotes: '"\'', yaml: true },
  markdown: { keywords: '', types: '', line: '', block: null, quotes: '' },
  text: null,
};
LEXERS.typescript = LEXERS.javascript;

function lexerFor(language) {
  const key = String(language || '').toLowerCase();
  const aliases = {
    js: 'javascript', mjs: 'javascript', cjs: 'javascript', jsx: 'javascript',
    ts: 'typescript', tsx: 'typescript', rs: 'rust', py: 'python', sh: 'bash', shell: 'bash',
    pgsql: 'sql', postgres: 'sql', postgresql: 'sql', yml: 'yaml', md: 'markdown',
  };
  return LEXERS[aliases[key] || key] || null;
}

/// Emit a highlighted span. Every branch escapes; no branch trusts the source.
function tokenSpan(kind, value) {
  return kind ? `<span class="syntax-${kind}">${esc(value)}</span>` : esc(value);
}

/// The generic token walk: strings and comments first (they swallow keywords), then numbers,
/// words and everything else. Written as one pass so a keyword inside a string cannot be coloured.
function highlightGeneric(source, rules) {
  // Anchored, non-global: a `g` flag here carries `lastIndex` between the test and the match,
  // which silently eats the first character of every identifier.
  const word = /^[A-Za-z_$][\w$]*/;
  const keywords = new Set(String(rules.keywords || '').split(/\s+/).filter(Boolean));
  const types = new Set(String(rules.types || '').split(/\s+/).filter(Boolean));
  const quotes = String(rules.quotes || '');
  let out = '', i = 0;
  while (i < source.length) {
    const rest = source.slice(i);
    const atLine = rules.line && rest.startsWith(rules.line);
    const atBlock = rules.block && rest.startsWith(rules.block[0]);
    if (atLine) {
      const end = rest.indexOf('\n');
      const text = end === -1 ? rest : rest.slice(0, end);
      out += tokenSpan('comment', text); i += text.length; continue;
    }
    if (atBlock) {
      // Block comments nest in Rust (`/* outer /* inner */ still */`), so the scan counts depth
      // rather than stopping at the first close. An unterminated comment takes the rest, which is
      // what an editor shows too.
      const open = rules.block[0], close = rules.block[1];
      let depth = 0, at = i;
      while (at < source.length) {
        if (source.startsWith(open, at)) { depth += 1; at += open.length; continue; }
        if (source.startsWith(close, at)) {
          depth -= 1; at += close.length;
          if (depth === 0) break;
          continue;
        }
        at += 1;
      }
      out += tokenSpan('comment', source.slice(i, at)); i = at; continue;
    }
    const first = source[i];
    if (quotes.includes(first)) {
      let j = i + 1;
      while (j < source.length) {
        if (source[j] === '\\') { j += 2; continue; }
        if (source[j] === first) { j++; break; }
        j++;
      }
      out += tokenSpan('string', source.slice(i, j)); i = j; continue;
    }
    if (/\d/.test(first)) {
      const match = /^\d[\w.]*/.exec(rest);
      out += tokenSpan('number', match[0]); i += match[0].length; continue;
    }
    if (/[A-Za-z_$]/.test(first)) {
      const match = word.exec(rest);
      const value = match ? match[0] : first;
      const kind = keywords.has(rules.sql ? value.toUpperCase() : value) ? 'keyword'
        : types.has(rules.sql ? value.toUpperCase() : value) || /^[A-Z]/.test(value) ? 'type' : '';
      out += tokenSpan(kind, value); i += value.length; continue;
    }
    out += esc(first); i += 1;
  }
  return out;
}

/// A tag: `<div class="x">`, `</span>`, `<!-- comment -->`. Attributes are named, values are
/// strings, and the braces are punctuation — which is what makes markup readable at a glance.
function highlightMarkup(source) {
  let out = '', i = 0;
  while (i < source.length) {
    if (source.startsWith('<!--', i)) {
      const end = source.indexOf('-->', i + 4);
      const stop = end === -1 ? source.length : end + 3;
      out += tokenSpan('comment', source.slice(i, stop)); i = stop; continue;
    }
    if (source[i] === '<' && source.startsWith('<!', i)) {
      const end = source.indexOf('>', i);
      const stop = end === -1 ? source.length : end + 1;
      out += tokenSpan('punct', source.slice(i, stop)); i = stop; continue;
    }
    if (source[i] === '<') {
      const end = source.indexOf('>', i);
      const stop = end === -1 ? source.length : end + 1;
      const tag = source.slice(i, stop);
      out += tag.replace(/^(<\/?)([\w:-]*)|([\w:-]+)(=)("[^"]*"|'[^']*')|(\/?>)$|(\s+)/g,
        (_match, open, name, attr, equals, value, close, space) => {
          if (open !== undefined) return `<span class="syntax-punct">${esc(open)}</span>${name ? `<span class="syntax-tag">${esc(name)}</span>` : ''}`;
          if (attr) return `<span class="syntax-attr">${esc(attr)}</span>${esc(equals)}${tokenSpan('string', value)}`;
          if (close) return `<span class="syntax-punct">${esc(close)}</span>`;
          return space || esc(_match);
        });
      i = stop; continue;
    }
    out += esc(source[i]); i += 1;
  }
  return out;
}

/// CSS: selectors, `{ }` blocks, properties, and values. Enough to read a stylesheet fluently.
function highlightCss(source) {
  const rules = /(\/\*[\s\S]*?(?:\*\/|$))|("(?:\\.|[^"\\])*(?:"|$)|'(?:\\.|[^'\\])*(?:'|$))|([{};])|(?:^|(?<=[};\n]))\s*(-?[a-zA-Z][a-zA-Z-]*)(\s*:)|(#[0-9a-fA-F]{3,8})|(\b\d+(?:\.\d+)?(?:px|rem|em|%|vh|vw|s|ms)?\b)/g;
  let out = '', end = 0, match;
  while ((match = rules.exec(source))) {
    out += esc(source.slice(end, match.index));
    if (match[1]) out += tokenSpan('comment', match[1]);
    else if (match[2]) out += tokenSpan('string', match[2]);
    else if (match[3]) out += tokenSpan('punct', match[3]);
    else if (match[4]) out += `<span class="syntax-prop">${esc(match[4])}</span>${esc(match[5])}`;
    else if (match[6]) out += tokenSpan('number', match[6]);
    else if (match[7]) out += tokenSpan('number', match[7]);
    end = rules.lastIndex;
  }
  return out + esc(source.slice(end));
}

// Lightweight display lexer, not a compiler. Escape every token; unfinished
// strings/comments are valid while the model is streaming a code block.
function highlightCode(source, language) {
  const key = String(language || '').toLowerCase();
  if (/^(html?|xhtml|vue|svg)$/.test(key)) return highlightMarkup(source);
  if (/^(css|scss|less)$/.test(key)) return highlightCss(source);
  const rules = lexerFor(key);
  if (!rules) return esc(source);
  try {
    return highlightGeneric(source, rules);
  } catch {
    // A lexer that fails must never eat the user's code: show it plainly instead.
    return esc(source);
  }
}

// A code block is a producible artifact, not a wall of text. The header says what it is; the
// actions let a person take it (copy), keep it (download) or — for anything a browser can run —
// run it: the green button turns this answer's code into workspace files and opens the page in the
// panel beside the conversation. That button is the difference between reading a generated app and
// using one.
const RUNNABLE = new Set(['html', 'htm']);
function fenceActions(language) {
  const lang = String(language || '').toLowerCase();
  const label = typeof fenceLabel === 'function' ? fenceLabel(lang) : esc(lang);
  const runnable = RUNNABLE.has(lang);
  return { label, runnable };
}
// A fence can hold a diagram rather than code. Both are handled before the code block below, and
// both fall back to showing their source when they cannot be drawn — the source is still the
// answer, and a reply that renders as a blank box is worse than one that renders as text.
let fenceIndex = 0;
markdown.renderer.rules.fence = (tokens, idx) => {
  const token = tokens[idx];
  const language = token.info.trim().split(/\s+/)[0] || 'text';
  if (String(language).toLowerCase() === 'mermaid') {
    return mermaidBlock(token.content, fenceIndex++);
  }
  if (isSvgFence(language, token.content)) {
    return svgBlock(token.content);
  }
  const { label, runnable } = fenceActions(language);
  const code = token.content;
  const source = attr(code);
  return `<div class="code-block" data-lang="${attr(language)}">`
    + `<div class="code-block-header"><span class="code-lang">${esc(label)}</span>`
    + `<div class="code-actions">`
    + `<button type="button" class="code-action" data-copy-code data-code="${source}" title="Copy this code">${ICONS['copy'] || ''}<span>Copy</span></button>`
    + `<button type="button" class="code-action" data-download-code="${esc(language)}" data-code="${source}" title="Save this code as a file">${ICONS['download'] || ''}<span>Save as file</span></button>`
    + (runnable ? `<button type="button" class="code-run" data-run-code="${source}" title="Write these files to your workspace and open the page">${ICONS['play'] || ''}<span>Run</span></button>` : '')
    + `</div></div>`
    + `<pre tabindex="0" aria-label="${esc(label)} code"><code>${highlightCode(code, language)}</code></pre></div>`;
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
// Pace of the streaming reveal, and the streams currently arriving. These sat right above this
// function and were taken out by accident when the old SVG topology renderer was deleted.
let streamSpeed = 'calm';
try {
  const saved = localStorage.getItem('mosh-desk-stream-speed');
  if (['calm', 'balanced', 'instant'].includes(saved)) streamSpeed = saved;
} catch {}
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
  // "Finishing reply" during the drain is a real state: the text has all arrived and is still
  // being revealed. The rest says only what is happening, in one word where one word will do.
  const label=entry ? entry.networkDone?'Finishing reply…':entry.visible?'Replying…':'Thinking…' : pending?.text && pending.author?.includes('Neon') ? pending.text : work?.running ? work.label : pending ? 'Working…' : work?.label;
  const elapsed=work?.running ? ` · ${Math.floor((Date.now()-work.started)/1000)}s` : '';
  $('stream-status').textContent=(running?'':work?.failed?'! ':'✓ ')+(label||'Working…')+elapsed;
  $('reveal-now-btn').hidden=!entry;
  const box=$('messages');
  const away=box.scrollHeight-box.scrollTop-box.clientHeight>80;
  $('jump-latest-btn').textContent=away&&running?'Live work below ↓':'Jump to latest';
  // A quiet status line above the composer, not a banner: one dot, one sentence, no border
  // fighting the conversation for attention.
  toolbar.dataset.streaming = entry ? 'true' : 'false';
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
  STATE.token = j.state.token || '';
  STATE.token_set = !!j.state.token_set;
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
  // The only place the state is written down for a person. It is silent on screen — a dot cannot
  // say "online" — so the words have to reach a screen reader or the dot is decoration.
  const announce = (online) => {
    lbl.textContent = online ? 'Online' : 'Offline';
    const label = online ? 'Brain connected' : 'Brain offline';
    pill.setAttribute('aria-label', label + '. Check again');
    pill.title = label + ' · click to check again';
  };
  // Retain the last known label/dot while refreshing; no width jump or false offline state.
  try {
    const r = await fetch('/api/desk/brain-health', { signal: AbortSignal.timeout(12000) });
    if (!r.ok) throw new Error('Health HTTP ' + r.status);
    const j = await r.json();
    STATE.brainOnline = j.ok === true;
    pill.dataset.state = STATE.brainOnline ? 'online' : 'offline';
    announce(STATE.brainOnline);
  } catch {
    STATE.brainOnline = false;
    pill.dataset.state = 'offline';
    announce(false);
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

// The orchestration card used to sit here: a stage badge, an SVG topology, a grid of agent
// boxes with mechanics pills, a gateway URL, and a "Permit Download & Run" banner. It answered a
// question nobody asked -- which agents exist -- instead of the one they did: what came out.
// The chat renders `renderRun` from output.js now, and a page previews in the panel beside it.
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
            ${renderRun({ chatId: chat.id, id: m.id }, m.run)}
          </div>`;
      }
      const live = liveStreams.get(chat.id + ':' + m.id);
      const displayedText = live ? live.visible : m.text;
      const isUser = m.role === 'user';
      const copyBtn = m.text && !String(m.id).startsWith('pending-')
        ? `<div class="message-actions"><button type="button" class="msg-copy-btn" data-copy-message="${messageIndex}" aria-label="${isUser ? 'Copy message' : 'Copy response'}">${ICONS['copy'] || ''} Copy</button></div>`
        : '';
      const bodyHtml =
        m.status === 'streaming' && !displayedText
          ? `<div class="bubble work-placeholder">
              <div class="work-placeholder-line"><div class="typing" aria-hidden="true"><span></span><span></span><span></span></div><span>Thinking…</span></div>
              <div class="work-skeleton" aria-hidden="true"><i></i><i></i><i></i></div>
            </div>`
          : isUser
            ? `<div class="bubble">${esc(m.text)}</div>`
            : `<div class="bubble">${renderMarkdown(displayedText)}</div>`;
      return `
        <div class="msg ${isUser ? 'user' : 'assistant'}" id="msg-${m.id}" aria-busy="${m.status === 'streaming'}">
          <div class="msg-meta">
            <span class="msg-author">${esc(isUser ? 'You' : (m.author || 'Mosh'))}</span>
            <span class="msg-time">${fmtTime(m.ts)}</span>
            ${!isUser && m.model && m.status !== 'streaming' ? `<span class="msg-model" title="${attr(m.model)}">${esc(uiTextFmt('chat.model', { model: m.model }))}</span>` : ''}
            ${m.status === 'sending' ? '<span class="delivery-state">Sending…</span>' : m.role === 'user' && m.status === 'error' ? '<span class="delivery-state">Not confirmed</span>' : ''}
            ${!isUser && m.status === 'streaming' ? '<span class="msg-streaming" aria-hidden="true"></span>' : ''}
            ${m.status === 'error' ? '<span class="delivery-state">· needs attention</span>' : ''}
          </div>
          ${m.interaction?.outcome === 'success' ? '<div class="message-work-state work-success">✓ SQL transaction committed</div>' : ''}
          ${skillBadges ? `<div class="skill-chips">${skillBadges}</div>` : ''}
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
      body:JSON.stringify({message:text,skill_ids:skillIds,mode:selectedMode()}),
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
      role: selectedMode() === 'build' ? 'coding' : 'thinking',
      // The brain needs the mode to know whether to answer or to propose. Without it, plan mode
      // is only a client-side decision not to orchestrate, and the model still writes a document.
      mode: selectedMode(),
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
    } else if (event.type === 'done') {
      // Which model answered, kept on the message: the pool fails over silently, so this is the
      // only way a person can tell "the answer got worse" from "a weaker model answered".
      if (event.model) msg.model = String(event.model);
      terminal = true;
    }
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
  const [treeResponse, allResponse] = await Promise.all([
    fetch('/api/desk/workspace'),
    fetch('/api/desk/all-files'),
  ]);
  const tree = await treeResponse.json();
  const all = await allResponse.json();
  const chats = tree.chats || [];
  STATE.workspaceTree = tree;
  $('files-count').textContent = tree.file_count
    ? `${tree.file_count} file${tree.file_count === 1 ? '' : 's'}`
    : '';

  // A tree, because that is the shape of the thing: a conversation holds projects, a project
  // holds the files one answer produced. Folders remember being open, so coming back to the tab
  // lands where the person left off instead of collapsing everything again.
  const open = workspaceOpenFolders();
  const branch = (node, depth) => {
    const id = node.key || node.name;
    const expanded = open.has(id);
    return `<li class="tree-node" data-depth="${depth}">
      <div class="tree-row tree-folder ${expanded ? 'is-open' : ''}" data-tree-toggle="${attr(id)}" role="button" tabindex="0">
        <span class="tree-caret" aria-hidden="true">${ICONS['chevron-right'] || ''}</span>
        <span class="tree-icon" aria-hidden="true">${ICONS['folder'] || ''}</span>
        <span class="tree-name">${esc(node.name)}</span>
        <span class="tree-meta">${node.files.length}</span>
      </div>
      <ul class="tree-children" ${expanded ? '' : 'hidden'}>
        ${node.files.map((file) => `
          <li class="tree-node" data-depth="${depth + 1}">
            <div class="tree-row tree-file ${PREVIEW.file === file.key ? 'is-selected' : ''}">
              <span class="tree-icon lang-${attr(file.lang)}" aria-hidden="true">${ICONS['file-text'] || ''}</span>
              <button type="button" class="tree-name tree-open" data-open-file="${attr(file.key)}" title="Open ${attr(file.name)}">${esc(file.name)}</button>
              <span class="tree-actions">
                ${file.lang === 'html' ? `<button type="button" class="tree-run" data-preview-file="${attr(file.key)}" title="Preview ${attr(file.name)}">${ICONS['play'] || ''}</button>` : ''}
              </span>
            </div>
          </li>`).join('')}
      </ul>
    </li>`;
  };

  const workspaceHtml = chats.map((chat) => `<li class="tree-node" data-depth="0">
    <div class="tree-row tree-chat ${open.has('chat:' + chat.name) ? 'is-open' : ''}" data-tree-toggle="chat:${attr(chat.name)}" role="button" tabindex="0">
      <span class="tree-caret" aria-hidden="true">${ICONS['chevron-right'] || ''}</span>
      <span class="tree-icon" aria-hidden="true">${ICONS['message-circle'] || ''}</span>
      <span class="tree-name">${esc(chatTitleFor(chat.name))}</span>
      <span class="tree-meta">${chat.projects.reduce((n, p) => n + p.files.length, 0) + chat.loose_files.length}</span>
    </div>
    <ul class="tree-children" ${open.has('chat:' + chat.name) ? '' : 'hidden'}>
      ${chat.projects.map((project) => branch(project, 1)).join('')}
      ${chat.loose_files.length ? branch({ name: 'Loose files', key: `loose:${chat.name}`, files: chat.loose_files }, 1) : ''}
    </ul>
  </li>`).join('');

  const skills = (all.files || []).filter((key) => key.startsWith('skill:'));
  const brainFiles = (all.files || []).filter((key) => key.startsWith('brain:')).length;
  $('files-list').innerHTML = chats.length || skills.length
    ? `<ul class="file-tree">${workspaceHtml}</ul>`
      + (skills.length ? `<div class="tree-section-label">Skills</div><ul class="file-tree">${skills.map((key) => `
        <li class="tree-node" data-depth="0"><div class="tree-row tree-file">
          <span class="tree-icon lang-markdown" aria-hidden="true">${ICONS['file-text'] || ''}</span>
          <button type="button" class="tree-name tree-open" data-open-file="${attr(key)}">${esc(skillName(key))}</button>
        </div></li>`).join('')}</ul>` : '')
      + (brainFiles ? `<p class="hint tree-note">${brainFiles} file(s) on Mosh Brain.</p>` : '')
    : '<div class="chat-list-empty">No files yet. Ask for a page, then press <strong>Run</strong> on its code block.</div>';
  if (autoOpenKey) openAnyFile(autoOpenKey);
}

/// The conversation title for a chat folder, when the folder name is an id nobody recognises.
function chatTitleFor(name) {
  const chat = STATE.chats.find((c) => c.id === name);
  return chat?.title || name;
}

function skillName(key) {
  const raw = key.slice('skill:'.length);
  return raw.includes('_') ? raw.slice(raw.indexOf('_') + 1) : raw;
}

function workspaceOpenFolders() {
  try {
    const saved = JSON.parse(localStorage.getItem('mosh-desk-open-folders') || '[]');
    return new Set(Array.isArray(saved) ? saved : []);
  } catch { return new Set(); }
}

function toggleWorkspaceFolder(id) {
  const open = workspaceOpenFolders();
  if (open.has(id)) open.delete(id); else open.add(id);
  try { localStorage.setItem('mosh-desk-open-folders', JSON.stringify([...open])); } catch {}
  const row = document.querySelector(`[data-tree-toggle="${id.replace(/"/g, '')}"]`);
  const list = row?.parentElement?.querySelector(':scope > .tree-children');
  if (list) list.hidden = !open.has(id);
  row?.classList.toggle('is-open', open.has(id));
}

$('files-list').addEventListener('click', (event) => {
  const toggle = event.target.closest('[data-tree-toggle]');
  if (toggle) { toggleWorkspaceFolder(toggle.dataset.treeToggle); return; }
  const preview = event.target.closest('[data-preview-file]');
  if (preview) {
    event.stopPropagation();
    openPreview(preview.dataset.previewFile, preview.dataset.previewFile.split('/').pop());
    return;
  }
  const file = event.target.closest('[data-open-file]');
  if (file) { openProducedFile(file.dataset.openFile); }
});
// A file can arrive while the tab is open — a run finishing, a green button pressed in the panel.
// The button is the honest way to see it; nothing polls.
$('workspace-refresh')?.addEventListener('click', () => loadFilesTab());
$('files-list').addEventListener('keydown', (event) => {
  if (event.key !== 'Enter' && event.key !== ' ') return;
  const row = event.target.closest('[role="button"]');
  if (!row) return;
  event.preventDefault();
  row.click();
});

/// A produced page opens in the panel beside the conversation, where it runs; anything else lands
/// in the reader, where its text is the point.
function openProducedFile(key) {
  const name = String(key).split('/').pop();
  if (/^workspace:.+\.html?$/i.test(String(key)) && typeof openPreview === 'function') {
    // The key may not carry the source prefix (the Files tab sends it without one, the run cards
    // send it with), and a page with no preview URL would be shown as source. So the prefix is
    // added rather than assumed, and the sentence the route returns is what the panel displays.
    openPreview(key.startsWith('workspace:') ? key : 'workspace:' + key, name);
    return;
  }
  openAnyFile(key);
}
window.openProducedFile = openProducedFile;

window.openAnyFile = async function(key) {
  // The name, not the storage key: what a person calls the file is the last segment.
  const name = String(key).split('/').pop();
  $('file-title').textContent = name;
  $('file-meta').textContent = key.startsWith('workspace:') ? key.slice('workspace:'.length) : key;
  const view = $('file-content');
  view.textContent = 'Loading…';
  view.className = 'reply';
  $('file-preview-btn').hidden = true;
  if (key.startsWith('workspace:') || key.startsWith('skill:')) {
    const r = await fetch('/api/desk/local-file?key=' + encodeURIComponent(key));
    const j = await r.json();
    if (!r.ok) { view.textContent = j.error || 'This file could not be read.'; return; }
    // Coloured by the same lexer as a reply, so a file reads the same wherever it is opened.
    view.innerHTML = `<pre class="file-code"><code>${highlightCode(j.content || '', name)}</code></pre>`;
    if (j.preview_url && /\.html?$/i.test(name)) {
      const button = $('file-preview-btn');
      button.hidden = false;
      button.onclick = () => openPreview(key, name);
      button.innerHTML = `${ICONS['play'] || ''}<span>Open preview</span>`;
    }
    return;
  }
  const remote = key.replace(/^brain:/, '');
  const r = await fetch('/api/desk/brain-proxy/file?name=' + encodeURIComponent(remote));
  const j = await r.json();
  view.innerHTML = `<pre class="file-code"><code>${highlightCode(j.content || j.error || '', name)}</code></pre>`;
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
  // The token is never sent to the page, so the field starts empty and says whether one is
  // already stored. Leaving it blank keeps the stored token.
  $('set-token').value = '';
  $('set-token').placeholder = STATE.token_set ? 'Saved — leave blank to keep' : '(not set)';
}

window.saveDeskSettings = async function() {
  const r = await fetch('/api/desk/config', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      brain_url: $('set-brain-url').value.trim(),
      user: $('set-user').value.trim(),
      // Omit the token entirely when the field is blank, so saving the page does not wipe a
      // token that is already stored and was never shown to us.
      ...($('set-token').value.trim() ? { token: $('set-token').value.trim() } : {}),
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
  const resolved = preference === 'system' ? (systemTheme.matches ? 'light' : 'dark') : preference;
  document.documentElement.dataset.theme = resolved;
  document.querySelectorAll('[data-theme-choice]').forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.themeChoice === preference)));
  reflectThemeToggle(resolved);
  if (persist) { try { localStorage.setItem('mosh-desk-theme', preference); } catch {} }
}

/// The top bar's switch shows the theme you are in and offers the other one. A sun on a light
/// page would say "this is light", which the page already says; the button is the way out of it.
let themeToggleWired = false;
function reflectThemeToggle(resolved) {
  const button = $('theme-toggle');
  if (!button) return;
  const light = resolved === 'light';
  const label = light ? 'Switch to dark theme' : 'Switch to light theme';
  button.setAttribute('aria-label', label);
  button.title = label;
  button.dataset.mode = light ? 'light' : 'dark';
  button.innerHTML = `<span class="theme-icon" aria-hidden="true">${(light ? ICONS['moon'] : ICONS['sun']) || ''}</span>`;
  if (themeToggleWired) return;
  themeToggleWired = true;
  button.addEventListener('click', () => {
    // An explicit choice, so it stops following the system: a switch that snaps back on the next
    // system change is not a switch.
    applyTheme(document.documentElement.dataset.theme === 'light' ? 'dark' : 'light');
  });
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
// The preview tab toggles the panel the conversation already opened: on a phone the panel is a
// sheet over the chat, so closing it must not lose the file, and opening it must not refetch.
$('mobile-preview-btn').addEventListener('click', () => {
  if (document.getElementById('preview-panel').hidden) {
    if (PREVIEW.file) openPreview(PREVIEW.file, String(PREVIEW.file).split('/').pop());
    else notify('Press Run on a code block, or open a file in Files, to see it here.');
  } else {
    closePreview();
  }
  switchTab('chat');
});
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

// ---- Running a code block -------------------------------------------------
//
// The green button on a page block does the thing a person actually wants: it writes this answer's
// files to the workspace and opens the page in the panel, where its stylesheet and script are
// served beside it. It is the same path a run's files take — the server names and saves them — so
// there is one writer, one layout, and one place a bug can live.
async function runCodeBlock(button) {
  const chat = STATE.chats.find((c) => c.id === STATE.activeChatId);
  const message = chat?.messages.findLast((m) => m.role === 'assistant');
  if (!message) { notify('Open the answer you want to run first.'); return; }
  const task = lastUserText(chat) || chat.title || 'answer';
  const label = button.querySelector('span');
  const original = label ? label.textContent : '';
  button.disabled = true;
  if (label) label.textContent = 'Writing…';
  button.classList.add('is-running');
  try {
    const response = await fetch(`/api/desk/chats/${encodeURIComponent(chat.id)}/materialise`, {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ message_id: message.id, task }),
    });
    const data = await response.json();
    if (!response.ok) throw new Error(data.error || 'Could not write the files');
    const files = data.files || [];
    const page = files.find((file) => file.lang === 'html');
    if (!page) { notify('This answer has no page to run.'); return; }
    await openPreview(`workspace:${page.name}`, page.name.split('/').pop());
    if (label) label.textContent = 'Opened';
    await loadFilesTab();
  } catch (error) {
    notify('Could not run this block: ' + error.message);
    if (label) label.textContent = original;
  } finally {
    button.disabled = false;
    button.classList.remove('is-running');
    setTimeout(() => { if (button.isConnected && label) label.textContent = original; }, 2200);
  }
}

/// The most recent thing the person asked for — the honest name for the folder a click produces.
function lastUserText(chat) {
  return chat?.messages.findLast((m) => m.role === 'user')?.text || '';
}

$('messages').addEventListener('click', (event) => {
  const drawButton = event.target.closest('[data-draw-diagram]');
  if (drawButton) { drawDiagram(drawButton.dataset.drawDiagram); return; }
  const svgButton = event.target.closest('[data-open-svg]');
  if (svgButton) {
    // The drawing is already rebuilt from the allow-list; opening it is a view of that, not of the
    // model's original markup.
    const drawing = svgButton.closest('.diagram')?.querySelector('.diagram-static svg');
    if (drawing) openSvgInPanel(drawing.outerHTML);
    return;
  }
  const runButton = event.target.closest('[data-run-code]');
  if (runButton) { runCodeBlock(runButton); return; }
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
  // The mode switch is translated too, and it is not part of the picker's DOM.
  paintModeSwitch(language);
}

document.addEventListener('click', (event) => {
  const button = event.target.closest?.('button[data-language]');
  if (button) setUiLanguage(button.dataset.language);
});

// Page-level direction matters as soon as the choice is known, not only inside the meter.
document.documentElement.lang = uiLanguage();
document.documentElement.dir = uiDirection();

// ---- Plan or build --------------------------------------------------------
//
// One question, answered before the message is sent, because it changes what comes back:
//
//   Plan  — answer in words. A plan, an explanation, a review. No agent, no download, no prompt.
//   Build — build it. Mosh may plan specialists, and asks before it downloads or spends a request.
//
// The switch is not a model tier. The tier still exists and still decides which provider answers;
// it is chosen by the desk from the mode, so a person never has to know what a tier is to get a
// plan instead of an install dialog.
function selectedMode() {
  const active = [...document.querySelectorAll('.mode-option')].find(
    (button) => button.getAttribute('aria-pressed') === 'true',
  );
  return active?.dataset.mode === 'build' ? 'build' : 'plan';
}

const MODE_KEYS = { plan: 'mode.plan', build: 'mode.build' };
const MODE_HINT_KEYS = { plan: 'mode.plan_hint', build: 'mode.build_hint' };

/// Paint the switch from state. Called on load, on click, and whenever the language changes, so
/// the labels can never drift into a half-translated state.
function paintModeSwitch(lang) {
  const active = selectedMode();
  const language = lang || uiLanguage();
  document.querySelectorAll('.mode-option').forEach((button) => {
    const mode = button.dataset.mode === 'build' ? 'build' : 'plan';
    button.setAttribute('aria-pressed', mode === active ? 'true' : 'false');
    button.textContent = uiText(MODE_KEYS[mode], language);
    button.title = uiText(MODE_HINT_KEYS[mode], language);
    button.dir = uiDirection(language);
  });
}

function setMode(mode, language = uiLanguage()) {
  const next = mode === 'build' ? 'build' : 'plan';
  document.querySelectorAll('.mode-option').forEach((button) => {
    button.setAttribute('aria-pressed', button.dataset.mode === next ? 'true' : 'false');
  });
  try { localStorage.setItem('mosh-desk-mode', next); } catch {}
  paintModeSwitch(language);
  renderTierToggle();
  // The picker repaints the mode switch too, so it is given the same language — otherwise the
  // second paint would quietly fall back to the browser's own.
  renderLanguagePicker(language);
  if (next === 'build') loadQuota();
  return next;
}

/// Build is the heavy tier; plan is not. Kept as a function because the stream call asks it.
function tierSelected() {
  return selectedMode() === 'build';
}

function renderTierToggle() {
  // The build mode is metered, so the meter belongs to it. In plan mode it is hidden, because a
  // plan does not spend the allowance.
  const meter = $('tier-meter');
  if (meter) meter.hidden = selectedMode() !== 'build' || meter.dataset.available !== 'true';
}

function renderTierMeter(quota, lang = uiLanguage()) {
  const wrap = $('tier-meter'), fill = $('tier-meter-fill'), text = $('tier-meter-text');
  if (!wrap || !fill || !text || !quota) return;
  // Only meaningful in build mode: a plan does not spend the coding allowance, so showing the
  // meter there would imply it does.
  wrap.dataset.available = 'true';
  wrap.hidden = selectedMode() !== 'build';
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
let startMode = 'plan';
try { startMode = localStorage.getItem('mosh-desk-mode') === 'build' ? 'build' : 'plan'; } catch {}
setMode(startMode);
document.querySelectorAll('.mode-option').forEach((button) => {
  button.addEventListener('click', () => {
    if (selectedMode() === button.dataset.mode) return;
    setMode(button.dataset.mode);
  });
});
checkBrainHealth();
setInterval(checkBrainHealth, 30000);
loadQuota();
setInterval(loadQuota, 60000);
