//! The web UI, embedded directly in the Rust source.
//! Solid, non-glassmorphism "command console" aesthetic. All icons come from
//! the `actix-icons` crate and are injected server-side as inline SVG — no
//! hardcoded emoji, no CDN, no glassmorphism. Layout uses flexbox with
//! `min-width: 0` / `min-height: 0` to prevent overflow crashes.

/// Look up an icon by its kebab-case name and return the raw SVG markup.
/// Returns an empty string if the name is unknown.
fn ic(name: &str) -> String {
    actix_icons::get(name)
        .map(|i| i.svg())
        .unwrap_or_default()
        .to_string()
}

/// All icon names used by this UI (HTML body + JS dynamic content).
const ICONS_LIST: &[&str] = &[
    "brain", "message-circle", "file-text", "users", "wrench", "sparkles",
    "plus", "database", "key", "send", "copy", "play", "check", "circle-check",
    "circle-x", "chevron-right", "arrow-down", "code", "test-tube",
    "chart-bar", "pen-line", "list-checks", "globe", "lightbulb", "zap",
    "shield", "book", "bot", "flask-conical", "activity", "terminal",
    "refresh-cw",
];

/// Build a JSON object mapping icon names to their SVG strings, for use in JS.
/// Uses `serde_json` so the embedded SVG markup (which contains `"` and `<`)
/// is properly escaped into valid, parseable JSON/JS.
fn build_icons_json() -> String {
    let mut map = serde_json::Map::new();
    for name in ICONS_LIST {
        map.insert(name.to_string(), serde_json::Value::String(ic(name)));
    }
    serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_string())
}

const STYLE: &str = r##"
  :root{
    --bg:#0d1117; --bg-2:#0f141c;
    --surface:#161b22; --surface-2:#1c2330; --surface-3:#222b3a;
    --border:#2d3441; --border-light:#3a4252;
    --text:#e6edf3; --muted:#8b949e; --faint:#6b7280;
    --accent:#2dd4bf; --accent-hover:#5eead4; --accent-dim:#134e4a;
    --danger:#f87171; --danger-bg:#3f1d1d;
    --success:#4ade80; --success-bg:#14351f;
    --radius:10px; --radius-sm:6px; --radius-lg:14px;
    --mono:ui-monospace,"SF Mono",Menlo,Consolas,monospace;
    --sans:-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;
  }
  *{box-sizing:border-box;margin:0;padding:0}
  html,body{height:100%}
  body{font-family:var(--sans);color:var(--text);background:var(--bg);overflow:hidden;-webkit-font-smoothing:antialiased}
  svg{width:1em;height:1em;display:inline-block;vertical-align:middle;flex-shrink:0}

  /* layout shell */
  .app{display:grid;grid-template-columns:280px 1fr;height:100vh;overflow:hidden}

  /* sidebar */
  .sidebar{background:var(--bg-2);border-right:1px solid var(--border);display:flex;flex-direction:column;overflow-y:auto;min-height:0;padding:20px 18px}
  .brand{display:flex;align-items:center;gap:12px;margin-bottom:14px}
  .logo{width:38px;height:38px;border-radius:9px;display:grid;place-items:center;background:var(--accent);color:#062e28;font-size:20px;flex-shrink:0}
  .brand h1{font-size:18px;font-weight:800;letter-spacing:2px}
  .brand small{font-size:9px;color:var(--muted);letter-spacing:1.5px}
  .tagline{font-size:12px;color:var(--muted);line-height:1.5;padding:10px 12px;background:var(--surface);border:1px solid var(--border);border-radius:var(--radius-sm);margin-bottom:14px}
  .status{display:flex;flex-direction:column;gap:8px}
  .status .row{display:flex;align-items:center;gap:8px;font-size:12px;padding:8px 12px;background:var(--surface);border:1px solid var(--border);border-radius:var(--radius-sm)}
  .status .row svg{font-size:14px;color:var(--muted)}
  .status .row b{margin-left:auto;font-weight:600}
  .foot{margin-top:auto;padding-top:12px;font-size:10px;color:var(--faint);text-align:center;line-height:1.5;border-top:1px solid var(--border)}

  /* main */
  .main{display:flex;flex-direction:column;min-width:0;min-height:0;overflow:hidden;background:var(--bg)}
  .topbar{display:flex;align-items:center;gap:4px;padding:0 16px;border-bottom:1px solid var(--border);background:var(--bg-2);flex-shrink:0}
  .tab{display:flex;align-items:center;gap:7px;padding:11px 16px;font-weight:600;font-size:14px;color:var(--muted);cursor:pointer;border-bottom:2px solid transparent;transition:color .15s,border-color .15s;background:none}
  .tab:hover{color:var(--text)}
  .tab.active{color:var(--accent);border-bottom-color:var(--accent)}
  .topbar .spacer{flex:1}
  .pill{font-size:11px;color:var(--muted);padding:5px 11px;border-radius:999px;background:var(--surface);border:1px solid var(--border);display:flex;align-items:center;gap:5px}

  /* views */
  .view{flex:1;display:none;flex-direction:column;overflow:hidden;min-height:0}
  .view.active{display:flex}

  /* chat */
  .messages{flex:1;overflow-y:auto;padding:18px 20px;display:flex;flex-direction:column;gap:12px;min-height:0}
  .msg{max-width:80%;display:flex;flex-direction:column;animation:rise .3s ease both}
  .msg.user{align-self:flex-end;align-items:flex-end}
  .msg.assistant{align-self:flex-start;align-items:flex-start}
  @keyframes rise{from{opacity:0;transform:translateY(8px)}to{opacity:1;transform:none}}
  .bubble{padding:11px 15px;border-radius:12px;font-size:14px;line-height:1.6;white-space:pre-wrap;word-break:break-word}
  .msg.user .bubble{background:var(--accent);color:#062e28;font-weight:500;border-bottom-right-radius:4px}
  .msg.assistant .bubble{background:var(--surface);border:1px solid var(--border);border-bottom-left-radius:4px}
  .who{font-size:10px;color:var(--faint);margin:0 6px 3px;letter-spacing:1px;font-weight:600;text-transform:uppercase}
  .word{display:inline-block}
  .word.active{color:var(--accent);transition:color .12s}
  .typing span{display:inline-block;width:6px;height:6px;margin:0 2px;border-radius:50%;background:var(--accent);animation:blink 1s infinite}
  .typing span:nth-child(2){animation-delay:.2s}
  .typing span:nth-child(3){animation-delay:.4s}
  @keyframes blink{0%,100%{opacity:.25}50%{opacity:1}}
  .composer{display:flex;gap:10px;padding:12px 16px;border-top:1px solid var(--border);background:var(--bg-2);align-items:flex-end;flex-shrink:0}
  .composer textarea{flex:1;resize:none;height:44px;max-height:100px;padding:11px 14px;border-radius:var(--radius);border:1px solid var(--border);background:var(--surface);color:var(--text);font-size:14px;font-family:var(--sans);outline:none}
  .composer textarea:focus{border-color:var(--accent)}
  .send{height:44px;padding:0 18px;border:none;border-radius:var(--radius);font-weight:700;font-size:14px;color:#062e28;cursor:pointer;background:var(--accent);display:flex;align-items:center;gap:7px;transition:background .15s}
  .send:hover{background:var(--accent-hover)}

  /* files */
  .files-wrap{flex:1;display:flex;gap:14px;padding:16px;overflow:hidden;min-height:0}
  .file-col{flex:1;display:flex;flex-direction:column;overflow:hidden;min-width:0;min-height:0}
  .file-col h3{margin:0 0 10px;font-size:11px;letter-spacing:1.5px;color:var(--muted);text-transform:uppercase;display:flex;align-items:center;gap:6px}
  .file-input{display:flex;gap:8px;margin-bottom:12px}
  .file-input input{flex:1;padding:9px 12px;border-radius:var(--radius-sm);border:1px solid var(--border);background:var(--surface);color:var(--text);font-size:13px;font-family:var(--mono);outline:none}
  .file-input input:focus{border-color:var(--accent)}
  .file-input button{padding:0 14px;border:none;border-radius:var(--radius-sm);font-weight:700;color:#062e28;cursor:pointer;background:var(--accent);display:flex;align-items:center;gap:5px;font-size:13px}
  .file-list{display:flex;flex-direction:column;gap:6px;overflow-y:auto;min-height:0}
  .file-item{text-align:left;padding:9px 12px;border-radius:var(--radius-sm);border:1px solid var(--border);background:var(--surface);color:var(--text);font-family:var(--mono);font-size:12px;cursor:pointer;transition:border-color .15s}
  .file-item:hover{border-color:var(--accent)}
  .file-view{flex:1;overflow:auto;padding:16px;border-radius:var(--radius);background:var(--bg-2);border:1px solid var(--border);font-family:var(--mono);font-size:13px;line-height:1.7;white-space:pre-wrap;word-break:break-word;min-height:0}
  .file-view.empty{display:grid;place-items:center;color:var(--faint);font-family:var(--sans)}
  .fname{font-size:11px;color:var(--accent);margin-bottom:8px;font-family:var(--mono);font-weight:700}
  .tok-kw{color:#c084fc}.tok-str{color:#86efac}.tok-com{color:#64748b;font-style:italic}
  .tok-num{color:#fbbf24}.tok-punct{color:#7dd3fc}

  /* agents */
  .agents-wrap{flex:1;display:flex;gap:14px;padding:16px;overflow:hidden;min-height:0}
  .agent-col{flex:1;display:flex;flex-direction:column;overflow:hidden;min-width:0;min-height:0}
  .agent-card{background:var(--surface);border:1px solid var(--border);border-radius:var(--radius-lg);padding:16px;overflow-y:auto;flex:1;min-height:0}
  .agent-head{display:flex;align-items:center;gap:12px;padding-bottom:12px;border-bottom:1px solid var(--border)}
  .agent-ico{font-size:22px;width:40px;height:40px;display:grid;place-items:center;border-radius:var(--radius-sm);background:var(--surface-3);color:var(--accent);flex-shrink:0}
  .agent-name{font-size:14px;font-weight:700;letter-spacing:.5px}
  .agent-sub{font-size:11px;color:var(--muted);margin-top:2px}
  .agent-state{margin-left:auto;font-size:10px;font-weight:700;padding:4px 9px;border-radius:999px;background:var(--danger-bg);color:var(--danger);border:1px solid var(--danger)}
  .agent-state.on{background:var(--success-bg);color:var(--success);border-color:var(--success)}
  .agent-meta{display:flex;flex-direction:column;gap:6px;padding:12px 0}
  .agent-meta .row{display:flex;justify-content:space-between;align-items:center;font-size:12px;padding:7px 11px;border-radius:var(--radius-sm);background:var(--bg-2);border:1px solid var(--border)}
  .agent-meta .row span{color:var(--muted)}
  .agent-meta .row b{font-weight:600;color:var(--text);max-width:60%;text-align:right;word-break:break-all}
  .agent-meta .row b.mono{font-family:var(--mono);font-size:11px}
  .agent-desc{font-size:12px;color:var(--muted);line-height:1.5;margin-top:10px}
  .agent-test{flex:1;display:flex;flex-direction:column;gap:10px;overflow:hidden;min-height:0}
  .agent-test textarea,.agent-test input{resize:none;padding:11px 13px;border-radius:var(--radius);border:1px solid var(--border);background:var(--surface);color:var(--text);font-size:13px;font-family:var(--sans);outline:none}
  .agent-test textarea:focus,.agent-test input:focus{border-color:var(--accent)}
  .agent-reply{flex:1;overflow-y:auto;padding:14px;border-radius:var(--radius);background:var(--bg-2);border:1px solid var(--border);font-size:13px;line-height:1.6;white-space:pre-wrap;word-break:break-word;min-height:0}
  .agent-reply.empty{display:grid;place-items:center;color:var(--faint);text-align:center}
  .agent-reply.loading{color:var(--muted)}
  .agent-reply.error{color:var(--danger)}
  .research-opts{display:flex;gap:8px}
  .research-opts input{flex:1}
  .research-opts select{padding:11px 12px;border-radius:var(--radius);border:1px solid var(--border);background:var(--surface-2);color:var(--text);font-size:13px;font-family:var(--sans);outline:none;cursor:pointer}

  /* workforce */
  .workforce{margin-top:12px;background:var(--surface);border:1px solid var(--border);border-radius:var(--radius-lg);padding:16px;overflow:hidden;flex:1;display:flex;flex-direction:column;min-height:0}
  .workforce-head{display:flex;flex-direction:column;gap:3px;margin-bottom:12px}
  .workforce-head h3{margin:0;font-size:13px;letter-spacing:1.5px;color:var(--text);text-transform:uppercase}
  .workforce-sub{margin:0;font-size:11px;color:var(--muted)}
  .workforce-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(165px,1fr));gap:10px;overflow-y:auto;min-height:0;padding-right:4px}
  .wf-card{background:var(--bg-2);border:1px solid var(--border);border-radius:var(--radius);padding:12px;cursor:pointer;transition:border-color .15s,background .15s;outline:none}
  .wf-card:hover{border-color:var(--accent)}
  .wf-card.active{border-color:var(--accent);background:var(--surface-2)}
  .wf-ico{font-size:18px;width:34px;height:34px;display:grid;place-items:center;border-radius:var(--radius-sm);background:var(--surface-3);color:var(--accent);margin-bottom:8px}
  .wf-name{font-size:13px;font-weight:700}
  .wf-role{font-size:10px;color:var(--accent);margin-top:2px;text-transform:uppercase;letter-spacing:1px}
  .wf-desc{font-size:11px;color:var(--muted);margin-top:6px;line-height:1.4}
  .workforce-test{margin-top:auto;display:flex;flex-direction:column;gap:10px}
  .wt-head{display:flex;align-items:center;gap:8px}
  .wt-head b{font-size:14px;font-weight:700}
  .wt-head .agent-state{margin-left:auto}

  /* tools */
  .tools-wrap{flex:1;display:flex;gap:14px;padding:16px;overflow:hidden;min-height:0}
  .tool-col{flex:1;display:flex;flex-direction:column;overflow:hidden;min-width:0;min-height:0}
  .tool-col h3{margin:0 0 10px;font-size:11px;letter-spacing:1.5px;color:var(--muted);text-transform:uppercase;display:flex;align-items:center;gap:6px}
  .tool-list{flex:1;overflow-y:auto;display:flex;flex-direction:column;gap:8px;min-height:0;padding-right:4px}
  .tool-item{background:var(--surface);border:1px solid var(--border);border-radius:var(--radius);padding:12px;cursor:pointer;transition:border-color .15s,background .15s}
  .tool-item:hover{border-color:var(--accent)}
  .tool-item.active{border-color:var(--accent);background:var(--surface-2)}
  .tool-item-head{display:flex;align-items:center;gap:8px;margin-bottom:4px}
  .tool-item-name{font-size:13px;font-weight:600}
  .tool-cat{margin-left:auto;font-size:9px;letter-spacing:1px;color:var(--muted);text-transform:uppercase;border:1px solid var(--border);padding:2px 7px;border-radius:999px}
  .tool-item-desc{font-size:11px;color:var(--muted);line-height:1.4}
  .tool-run{background:var(--surface);border:1px solid var(--border);border-radius:var(--radius-lg);padding:16px;display:flex;flex-direction:column;gap:10px;flex:1;overflow:hidden;min-height:0}
  .tool-run-head{display:flex;align-items:center;gap:8px}
  .tool-run-head b{font-size:14px}
  .tool-id{margin-left:auto;font-size:11px;color:var(--accent);font-family:var(--mono)}
  .tool-desc{font-size:12px;color:var(--muted);line-height:1.5}
  .tool-run textarea{resize:none;flex:1;min-height:80px;padding:11px 13px;border-radius:var(--radius);border:1px solid var(--border);background:var(--bg-2);color:var(--text);font-size:12px;font-family:var(--mono);outline:none;min-height:0}
  .tool-run textarea:focus{border-color:var(--accent)}
  .tool-run-btns{display:flex;gap:8px}
  .tool-run-btns .send.ghost{background:var(--surface-2);color:var(--muted);border:1px solid var(--border)}
  .tool-run-btns .send.ghost:hover{color:var(--text)}

  .mono{font-family:var(--mono)}

  ::-webkit-scrollbar{width:8px;height:8px}
  ::-webkit-scrollbar-track{background:transparent}
  ::-webkit-scrollbar-thumb{background:var(--border-light);border-radius:4px}
  ::-webkit-scrollbar-thumb:hover{background:var(--muted)}

  @media(max-width:760px){.app{grid-template-columns:1fr}.sidebar{display:none}}
"##;

const SCRIPT: &str = r##"
const KEYWORDS=new Set(['fn','let','mut','const','use','async','await','pub','struct','impl','enum','match','if','else','for','while','return','true','false','null','move','ref','self','crate','mod','where','as','in','break','continue','static','trait','dyn']);
const $=id=>document.getElementById(id);
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
let _scrollQueued=false;
const requestScroll=()=>{if(_scrollQueued)return;_scrollQueued=true;requestAnimationFrame(()=>{_scrollQueued=false;const m=$('messages');m.scrollTop=m.scrollHeight;});};
const scrollBottom=()=>requestScroll();

function tokClass(w){
  const t=w.trim();
  if(t==='') return '';
  if(/^["'`]/.test(t)||/["'`]$/.test(t)) return 'tok-str';
  if(/^\/\//.test(t)||/^#/.test(t)||/^\/\*/.test(t)) return 'tok-com';
  if(/^\d/.test(t)) return 'tok-num';
  if(KEYWORDS.has(t)) return 'tok-kw';
  if(/^[{}()\[\];,.:=+\-*/<>!?]+$/.test(t)) return 'tok-punct';
  return '';
}

// Active-word tracking via a WeakMap (keyed by bubble) avoids a per-word
// querySelectorAll, and rAF-batched scrolling avoids a reflow per word — so
// long replies stay smooth. Per-word appends are simpler and crash-proof
// compared to batched fragments (which could hit a null lastChild).
const _activeByBubble=new WeakMap();
function appendWord(el,text,active){
  if(!el) return;
  const prev=_activeByBubble.get(el);
  if(prev) prev.classList.remove('active');
  const s=document.createElement('span');
  s.className='word'+(active?' active':'');
  s.textContent=text;
  el.appendChild(s);
  if(active){_activeByBubble.set(el,s);s.classList.add('active');}
  requestScroll();
}

function addMsg(who,text,streaming){
  const wrap=document.createElement('div');
  wrap.className='msg '+who;
  const whoEl=document.createElement('div');whoEl.className='who';whoEl.textContent=who==='user'?'YOU':'MOSH';
  const bub=document.createElement('div');bub.className='bubble';
  if(streaming){bub.classList.add('typing');bub.innerHTML='<span></span><span></span><span></span>';}
  else{bub.textContent=text;}
  wrap.appendChild(whoEl);wrap.appendChild(bub);
  $('messages').appendChild(wrap);scrollBottom();
  return bub;
}

async function sendChat(){
  const input=$('chat-input');const msg=input.value.trim();
  if(!msg) return;
  input.value='';input.disabled=true;$('send-btn').disabled=true;
  addMsg('user',msg,false);
  const bub=addMsg('assistant','',true);
  const el=bub;let started=false;let completed=false;
  try{
    const resp=await fetch('/api/chat',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({message:msg})});
    if(!resp.ok||!resp.body) throw new Error('HTTP '+resp.status);
    const reader=resp.body.getReader();const dec=new TextDecoder();let buf='';
    while(true){
      const {done,value}=await reader.read();
      if(done) break;
      buf+=dec.decode(value,{stream:true});
      let idx;
      while((idx=buf.indexOf('\n\n'))>=0){
        const raw=buf.slice(0,idx);buf=buf.slice(idx+2);
        const line=raw.split('\n').find(l=>l.startsWith('data: '));
        if(!line) continue;
        const data=JSON.parse(line.slice(6));
        if(data.type==='word'){
          if(!started){started=true;el.classList.remove('typing');el.textContent='';_activeByBubble.delete(el);}
          appendWord(el,data.word,true);
        }else if(data.type==='error'){
          if(!started){el.textContent='';_activeByBubble.delete(el);}
          el.classList.remove('typing');
          appendWord(el,'\n\n⚠ '+data.error,false);
          completed=true;
        }else if(data.type==='done'){
          completed=true;el.classList.remove('typing');
        }
      }
    }
    if(!completed) throw new Error('Connection closed before completion. Ask Mosh to continue.');
  }catch(e){
    el.classList.remove('typing');
    if(!started){el.textContent='';_activeByBubble.delete(el);}
    appendWord(el,'\n\n⚠ '+e.message,false);
  }
  input.disabled=false;$('send-btn').disabled=false;input.focus();
  scrollBottom();
}

async function loadStatus(){
  try{
    const r=await fetch('/api/status');const j=await r.json();
    $('st-keys').textContent=j.keys;
    $('st-model').textContent=j.model;
    $('st-db').textContent=j.db?'NeonDB':'in-memory';
    const sup=(j.agents&&j.agents.support)||{};
    const stateEl=$('agent-state');
    if(sup.enabled){stateEl.textContent='ONLINE';stateEl.classList.add('on');}
    else{stateEl.textContent='OFFLINE';stateEl.classList.remove('on');}
    $('ag-phone').textContent=sup.phone_number_id||'—';
    $('ag-graph').textContent=sup.graph_version||'—';
    $('ag-webhook').textContent=(sup.webhook_url?sup.webhook_url:'')+(sup.webhook_url?'':'/webhook/whatsapp');
    $('ag-conv').textContent=sup.conversations!=null?sup.conversations:'—';
    const res=(j.agents&&j.agents.research)||{};
    const rs=$('research-state');
    if(res.enabled){rs.textContent='ONLINE';rs.classList.add('on');}
    else{rs.textContent='OFFLINE';rs.classList.remove('on');}
    $('research-model').textContent=res.model||'—';
    $('research-queries').textContent=res.queries!=null?res.queries:0;
    $('research-endpoint').textContent=res.endpoint||'/api/agents/research';
  }catch(e){}
}

async function testAgent(){
  const msg=$('agent-msg').value.trim();
  const out=$('agent-reply');
  if(!msg){out.textContent='Type a message first.';out.className='agent-reply empty';return;}
  out.textContent='Mosh support agent is thinking…';out.className='agent-reply loading';
  try{
    const r=await fetch('/api/agents/support/test',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({message:msg})});
    const j=await r.json();
    if(j.error){out.textContent='⚠ '+j.error;out.className='agent-reply error';return;}
    out.textContent=j.reply;
    out.className='agent-reply';
    if(j.sent===true) out.textContent+='\n\n(sent to '+j.wa_id+' via WhatsApp)';
    if(j.sent===false) out.textContent+='\n\n(reply generated, but sending failed)';
  }catch(e){out.textContent='⚠ '+e.message;out.className='agent-reply error';}
}

async function testResearch(){
  const topic=$('research-topic').value.trim();
  const focus=$('research-focus').value.trim();
  const depth=$('research-depth').value;
  const out=$('research-reply');
  if(!topic){out.textContent='Enter a topic or question to research.';out.className='agent-reply empty';return;}
  out.textContent='Mosh research agent is compiling a report…';out.className='agent-reply loading';
  try{
    const r=await fetch('/api/agents/research',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({topic:topic,focus:focus||undefined,depth:depth})});
    const j=await r.json();
    if(j.error){out.textContent='⚠ '+j.error;out.className='agent-reply error';return;}
    out.textContent=j.report;
    out.className='agent-reply';
  }catch(e){out.textContent='⚠ '+e.message;out.className='agent-reply error';}
}

// ---- Full Mosh Workforce ----
const WF_ICONS={coder:'code',qa:'test-tube',analyst:'chart-bar',writer:'pen-line',summarizer:'list-checks',translator:'globe',explainer:'lightbulb',operator:'zap',security:'shield',docs:'book',support:'message-circle',research:'flask-conical'};
let WF_AGENTS=[];
let WF_ACTIVE=null;
const WF_SAMPLES={
  coder:'Write a Rust function that reverses a string by chars.',
  qa:'Review this logic for bugs: loop from i=0 to len, push arr[i] to out, then pop.',
  analyst:'Analyze these quarterly sales figures and name the top trend.',
  writer:'Write a short, punchy product update announcing the Mosh workforce.',
  summarizer:'Summarize this in three bullets: Mosh is a Rust AI workforce OS that coordinates specialized agents, runs a tool ecosystem, and powers a brain-driven agent roster for support, research, code, analysis and more.',
  translator:'Translate "The Mosh brain coordinates a growing workforce" into French.',
  explainer:'Explain how an AI agent workforce works, simply.',
  operator:'Break down "prepare a weekly status report" into steps and execute the outline.',
  security:'Audit this snippet for vulnerabilities: let cmd = format!("run {}", user_input); system(cmd).',
  docs:'Extract the key points and structure from this document: Mosh is a Rust-native AI workforce operating system. It runs a brain, a tool ecosystem, and a roster of agents including coder, qa, analyst, writer and security.'
};
async function loadWorkforce(){
  try{
    const r=await fetch('/api/agents');const j=await r.json();
    WF_AGENTS=j.agents||[];
    const wf=WF_AGENTS.filter(a=>a.workforce).flatMap(a=>a.workforce)||WF_AGENTS;
    const grid=$('workforce-grid');grid.innerHTML='';
    wf.forEach(a=>{
      const c=document.createElement('div');c.className='wf-card';c.dataset.id=a.id;
      const iconName=WF_ICONS[a.id]||'bot';
      c.innerHTML='<div class="wf-ico">'+(ICONS[iconName]||ICONS['bot'])+'</div><div class="wf-name">'+a.name+'</div><div class="wf-role">'+a.role+'</div><div class="wf-desc">'+a.description+'</div>';
      c.addEventListener('click',()=>selectWorkforce(a.id));
      grid.appendChild(c);
    });
    $('workforce-sub').textContent=wf.length+' brain-powered agents · running on the Mosh brain';
  }catch(e){$('workforce-sub').textContent='Could not load workforce: '+e.message;}
}
function selectWorkforce(id){
  WF_ACTIVE=id;
  const a=(WF_AGENTS.filter(x=>x.workforce).flatMap(x=>x.workforce)||WF_AGENTS).find(x=>x.id===id);
  document.querySelectorAll('.wf-card').forEach(c=>c.classList.toggle('active',c.dataset.id===id));
  if(a){
    $('wf-agent-name').textContent=a.name;
    $('wf-agent-id').textContent=a.id;
    $('wf-agent-desc').textContent=a.description;
    $('wf-agent-state').textContent='SELECTED';
    $('wf-agent-state').className='agent-state on';
    $('wf-input').placeholder='Type a task for '+a.name+'…';
  }
}
async function runWorkforce(){
  if(!WF_ACTIVE){$('wf-reply').textContent='Select an agent from the grid first.';$('wf-reply').className='agent-reply empty';return;}
  const input=$('wf-input').value.trim();
  const out=$('wf-reply');
  if(!input){out.textContent='Enter a task for the agent.';out.className='agent-reply empty';return;}
  out.textContent=WF_ACTIVE+' is working through the task…';out.className='agent-reply loading';
  try{
    const r=await fetch('/api/agents/'+encodeURIComponent(WF_ACTIVE),{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({input:input})});
    const j=await r.json();
    if(j.error){out.textContent='⚠ '+j.error;out.className='agent-reply error';return;}
    out.textContent=j.reply;out.className='agent-reply';
  }catch(e){out.textContent='⚠ '+e.message;out.className='agent-reply error';}
}

let TOOLS=[];
let SAMPLES={
  text_stats:'{"text":"Mosh is a Rust-native AI workforce operating system. It coordinates specialized agents."}',
  json_tool:'{"json":"{\\\"name\\\":\\\"Mosh\\\",\\\"agents\\\":[\\\"support\\\",\\\"research\\\"]}","mode":"pretty"}',
  markdown_strip:'{"markdown":"# Mosh\\n\\n**One brain**, a *workforce*.\\n\\n## Layers\\n- Core\\n- Agents\\n\\n[link](https://example.com)"}',
  slugify:'{"text":"Mosh — The AI Workforce OS!","sep":"-"}',
  case_convert:'{"text":"hello world from mosh","to":"snake"}',
  base64_codec:'{"data":"Hello Mosh","mode":"encode"}',
  url_codec:'{"data":"Mosh brain? q=1","mode":"encode"}',
  word_freq:'{"text":"the mosh brain the mosh workforce the mosh system","top":3}',
  text_diff:'{"a":"one\\ntwo\\nthree","b":"one\\ntwo\\nfour"}',
  random_gen:'{"kind":"uuid"}'
};

async function loadTools(){
  try{
    const r=await fetch('/api/tools');const j=await r.json();
    TOOLS=(j.tools||[]);
    const list=$('tool-list');list.innerHTML='';
    TOOLS.forEach(t=>{
      const b=document.createElement('div');b.className='tool-item';
      b.innerHTML='<div class="tool-item-head"><span class="tool-item-name">'+t.name+'</span><span class="tool-cat">'+t.category+'</span></div><div class="tool-item-desc">'+t.description+'</div>';
      b.onclick=()=>selectTool(t.id);
      list.appendChild(b);
    });
  }catch(e){}
}

function selectTool(id){
  const t=TOOLS.find(x=>x.id===id);if(!t)return;
  document.querySelectorAll('.tool-item').forEach(el=>el.classList.remove('active'));
  const items=document.querySelectorAll('.tool-item');
  items.forEach(el=>{if(el.textContent.includes(t.name))el.classList.add('active');});
  $('tool-name').textContent=t.name;
  $('tool-id').textContent=t.id;
  $('tool-desc').textContent=t.description;
  $('tool-args').value=SAMPLES[id]||'{}';
  $('tool-result').textContent='Ready. Press "Run tool".';
  $('tool-result').className='agent-reply empty';
}

async function runTool(){
  const id=$('tool-id').textContent;
  if(id==='—'){$('tool-result').textContent='Select a tool first.';$('tool-result').className='agent-reply empty';return;}
  let args;
  try{args=JSON.parse($('tool-args').value||'{}');}
  catch(e){$('tool-result').textContent='⚠ Invalid JSON arguments: '+e.message;$('tool-result').className='agent-reply error';return;}
  const out=$('tool-result');
  out.textContent='Running '+id+'…';out.className='agent-reply loading';
  try{
    const r=await fetch('/api/tools/'+encodeURIComponent(id),{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(args)});
    const j=await r.json();
    if(j.error){out.textContent='⚠ '+j.error;out.className='agent-reply error';return;}
    out.textContent=JSON.stringify(j.result,null,2);
    out.className='agent-reply';
  }catch(e){out.textContent='⚠ '+e.message;out.className='agent-reply error';}
}

async function loadFiles(){
  try{
    const r=await fetch('/api/files');const j=await r.json();
    const list=$('file-list');list.innerHTML='';
    (j.files||[]).forEach(f=>{
      const b=document.createElement('button');b.className='file-item';b.textContent=f;
      b.onclick=()=>{$('file-name').value=f;openFile(f);};
      list.appendChild(b);
    });
  }catch(e){}
}

async function openFile(name){
  const view=$('file-view');view.classList.remove('empty');
  try{
    const r=await fetch('/api/file?name='+encodeURIComponent(name));
    const ct=r.headers.get('content-type')||'';
    if(ct.includes('application/json')){
      const j=await r.json();
      if(j.error){view.innerHTML='<div class="fname"></div><span style="color:#f87171">⚠ '+j.error+'</span>';return;}
      view.innerHTML='<div class="fname">'+j.name+'</div>';
      const words=j.content.split(/(\s+)/);
      for(const w of words){
        if(w==='') continue;
        const s=document.createElement('span');
        s.className='word '+tokClass(w);
        s.textContent=w;
        view.appendChild(s);
        await sleep(14);
      }
    }else{
      const blob=await r.blob();const a=document.createElement('a');
      a.href=URL.createObjectURL(blob);a.download=name;a.click();
    }
  }catch(e){view.innerHTML='<span style="color:#f87171">⚠ '+e.message+'</span>';}
}

document.querySelectorAll('.tab').forEach(t=>t.addEventListener('click',()=>{
  document.querySelectorAll('.tab').forEach(x=>x.classList.remove('active'));
  document.querySelectorAll('.view').forEach(x=>x.classList.remove('active'));
  t.classList.add('active');
  $('view-'+t.dataset.view).classList.add('active');
}));
$('send-btn').addEventListener('click',sendChat);
$('chat-input').addEventListener('keydown',e=>{if(e.key==='Enter'&&!e.shiftKey){e.preventDefault();sendChat();}});
$('open-file-btn').addEventListener('click',()=>{const n=$('file-name').value.trim();if(n)openFile(n);});
$('file-name').addEventListener('keydown',e=>{if(e.key==='Enter'){e.preventDefault();const n=$('file-name').value.trim();if(n)openFile(n);}});
$('agent-send-btn').addEventListener('click',testAgent);
$('agent-msg').addEventListener('keydown',e=>{if(e.key==='Enter'&&!e.shiftKey){e.preventDefault();testAgent();}});
$('research-send-btn').addEventListener('click',testResearch);
$('research-topic').addEventListener('keydown',e=>{if(e.key==='Enter'&&!e.shiftKey){e.preventDefault();testResearch();}});
$('tool-run-btn').addEventListener('click',runTool);
$('tool-sample-btn').addEventListener('click',()=>{const id=$('tool-id').textContent;if(SAMPLES[id]){$('tool-args').value=SAMPLES[id];}});
$('wf-run-btn').addEventListener('click',runWorkforce);
$('wf-input').addEventListener('keydown',e=>{if(e.key==='Enter'&&!e.shiftKey){e.preventDefault();runWorkforce();}});
$('wf-sample-btn').addEventListener('click',()=>{if(WF_ACTIVE&&WF_SAMPLES[WF_ACTIVE]){$('wf-input').value=WF_SAMPLES[WF_ACTIVE];}});

loadStatus();loadFiles();loadTools();loadWorkforce();
addMsg('assistant','Mosh leader brain is online. Ask me anything, open the Files tab to stream a file, the Agents tab to test the full workforce and the WhatsApp support + research agents, or the Tools tab to run the Mosh tool ecosystem.',false);
"##;

/// Build and return the full HTML page with actix-icons SVGs injected.
pub fn index() -> String {
    let icons_json = build_icons_json();
    let brain = ic("brain");
    let chat = ic("message-circle");
    let files = ic("file-text");
    let agents = ic("users");
    let tools = ic("wrench");
    let sparkles = ic("sparkles");
    let plus = ic("plus");
    let database = ic("database");
    let key = ic("key");
    let send_ic = ic("send");
    let copy_ic = ic("copy");
    let play_ic = ic("play");
    let msg_circle = ic("message-circle");
    let flask = ic("flask-conical");

    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>MOSH — Leader Brain</title>
<style>{style}</style>
</head>
<body>
<div class="app">
  <aside class="sidebar">
    <div class="brand">
      <div class="logo">{brain}</div>
      <div><h1>MOSH</h1><small>LEADER BRAIN</small></div>
    </div>
    <div class="tagline">One brain. A growing workforce. One system. Chat with the brain, or ask for a file.</div>
    <div class="status">
      <div class="row">{key}<span>Groq keys</span><b id="st-keys">—</b></div>
      <div class="row">{sparkles}<span>Model</span><b id="st-model">—</b></div>
      <div class="row">{database}<span>Database</span><b id="st-db">—</b></div>
    </div>
    <div class="foot">Actix-web · streaming SSE<br/>keys rotate apikey-1…5</div>
  </aside>

  <main class="main">
    <div class="topbar">
      <div class="tab active" data-view="chat">{chat}Chat</div>
      <div class="tab" data-view="files">{files}Files</div>
      <div class="tab" data-view="agents">{agents}Agents</div>
      <div class="tab" data-view="tools">{tools}Tools</div>
      <div class="spacer"></div>
      <div class="pill">streaming · word-by-word</div>
    </div>

    <section class="view active" id="view-chat">
      <div class="messages" id="messages"></div>
      <div class="composer">
        <textarea id="chat-input" placeholder="Ask the Mosh brain anything…"></textarea>
        <button class="send" id="send-btn">{send_ic}Send</button>
      </div>
    </section>

    <section class="view" id="view-files">
      <div class="files-wrap">
        <div class="file-col">
          <h3>{files}Request a file</h3>
          <div class="file-input">
            <input id="file-name" placeholder="example.rs" />
            <button id="open-file-btn">{plus}Open</button>
          </div>
          <h3 style="margin-top:14px">{files}Available</h3>
          <div class="file-list" id="file-list"></div>
        </div>
        <div class="file-col">
          <h3>{terminal}Display</h3>
          <div class="file-view empty" id="file-view">Open a file to see it streamed, highlighted and animated word by word.</div>
        </div>
      </div>
    </section>

    <section class="view" id="view-agents">
      <div class="agents-wrap">
        <div class="agent-col">
          <h3>{agents}Agents</h3>
          <div class="agent-card" id="agent-support">
            <div class="agent-head">
              <span class="agent-ico" aria-hidden="true">{msg_circle}</span>
              <div>
                <div class="agent-name">CUSTOMER SUPPORT</div>
                <div class="agent-sub">WhatsApp · first agent</div>
              </div>
              <span class="agent-state" id="agent-state">—</span>
            </div>
            <div class="agent-meta">
              <div class="row"><span>Channel</span><b id="ag-channel">WhatsApp Cloud API</b></div>
              <div class="row"><span>Phone number ID</span><b id="ag-phone">—</b></div>
              <div class="row"><span>Graph version</span><b id="ag-graph">—</b></div>
              <div class="row"><span>Webhook</span><b id="ag-webhook" class="mono">—</b></div>
              <div class="row"><span>Conversations</span><b id="ag-conv">—</b></div>
            </div>
            <p class="agent-desc">
              Receives inbound WhatsApp messages on the webhook, generates a reply with the
              Mosh brain, and sends it back — with per-contact conversation memory.
            </p>
          </div>

          <div class="agent-card" id="agent-research">
            <div class="agent-head">
              <span class="agent-ico" aria-hidden="true">{flask}</span>
              <div>
                <div class="agent-name">RESEARCH</div>
                <div class="agent-sub">Brain · second agent</div>
              </div>
              <span class="agent-state on" id="research-state">ONLINE</span>
            </div>
            <div class="agent-meta">
              <div class="row"><span>Channel</span><b>Mosh brain (Groq)</b></div>
              <div class="row"><span>Model</span><b id="research-model">—</b></div>
              <div class="row"><span>Powered by</span><b>LLM reasoning</b></div>
              <div class="row"><span>Queries run</span><b id="research-queries">0</b></div>
              <div class="row"><span>Endpoint</span><b id="research-endpoint" class="mono">/api/agents/research</b></div>
            </div>
            <p class="agent-desc">
              Turns a topic or question into a structured report — summary, key findings,
              analysis and next steps — with a short history of recent queries for context.
            </p>
          </div>
        </div>
        <div class="agent-col">
          <h3>Test the agent</h3>
          <div class="agent-test">
            <textarea id="agent-msg" placeholder="Type a customer message to test the support agent…"></textarea>
            <button class="send" id="agent-send-btn">{send_ic}Generate reply</button>
            <div class="agent-reply empty" id="agent-reply">The agent's reply will appear here.</div>
          </div>

          <div class="agent-test">
            <input id="research-topic" placeholder="Topic or question to research…" />
            <div class="research-opts">
              <input id="research-focus" placeholder="Focus (optional)" />
              <select id="research-depth">
                <option value="brief">Brief</option>
                <option value="standard" selected>Standard</option>
                <option value="deep">Deep</option>
              </select>
            </div>
            <button class="send" id="research-send-btn">{send_ic}Research</button>
            <div class="agent-reply empty" id="research-reply">The research report will appear here.</div>
          </div>
        </div>
      </div>

      <div class="workforce">
        <div class="workforce-head">
          <h3>Full Mosh Workforce</h3>
          <p class="workforce-sub" id="workforce-sub">Loading the roster…</p>
        </div>
        <div class="workforce-grid" id="workforce-grid"></div>
        <div class="workforce-test">
          <div class="wt-head">
            <b id="wf-agent-name">—</b>
            <span class="tool-id mono" id="wf-agent-id">—</span>
            <span class="agent-state" id="wf-agent-state">—</span>
          </div>
          <p class="tool-desc" id="wf-agent-desc">Select an agent to test it.</p>
          <textarea id="wf-input" placeholder="Type a task for this agent…"></textarea>
          <div class="tool-run-btns">
            <button class="send" id="wf-run-btn">{play_ic}Run agent</button>
            <button class="send ghost" id="wf-sample-btn">{copy_ic}Fill sample</button>
          </div>
          <div class="agent-reply empty" id="wf-reply">The agent's reply will appear here.</div>
        </div>
      </div>
    </section>

    <section class="view" id="view-tools">
      <div class="tools-wrap">
        <div class="tool-col">
          <h3>{tools}Tool ecosystem</h3>
          <div class="tool-list" id="tool-list"></div>
        </div>
        <div class="tool-col">
          <h3>{play_ic}Run a tool</h3>
          <div class="tool-run">
            <div class="tool-run-head">
              <b id="tool-name">—</b>
              <span class="tool-id mono" id="tool-id">—</span>
            </div>
            <p class="tool-desc" id="tool-desc">Select a tool to see its parameters.</p>
            <textarea id="tool-args" placeholder='Arguments as JSON, e.g. {{"text":"hello world"}}'></textarea>
            <div class="tool-run-btns">
              <button class="send" id="tool-run-btn">{play_ic}Run tool</button>
              <button class="send ghost" id="tool-sample-btn">{copy_ic}Fill sample</button>
            </div>
            <div class="agent-reply empty" id="tool-result">The tool result will appear here.</div>
          </div>
        </div>
      </div>
    </section>
  </main>
</div>

<script>
const ICONS = {icons};
{script}
</script>
<script>
(async()=>{{try{{const r=await fetch('/auth/me');if(!r.ok)return;const data=await r.json();if(!data.account)return;
const bar=document.createElement('div');bar.style.cssText='position:fixed;right:18px;bottom:10px;z-index:1000;padding:7px 12px;border-radius:10px;background:#18181b;color:#fafafa;font:12px system-ui;display:flex;gap:12px;align-items:center';
const user=document.createElement('span');user.textContent='GitHub · '+data.account.login;bar.appendChild(user);
const button=document.createElement('button');button.textContent='Sign out';button.style.cssText='background:#fafafa;color:#18181b;border:0;border-radius:6px;padding:5px 9px;cursor:pointer';button.onclick=async()=>{{button.disabled=true;try{{await fetch('/auth/logout',{{method:'POST'}});}}finally{{location.href='/';}}}};bar.appendChild(button);document.body.appendChild(bar);
for(const id of ['set-user','set-token','set-brain-url']){{const el=document.getElementById(id);if(el){{el.disabled=true;el.closest('.field').hidden=true;}}}}
}}catch{{}}}})();
</script></body>
</html>"##,
        style = STYLE,
        script = SCRIPT,
        icons = icons_json,
        brain = brain,
        chat = chat,
        files = files,
        agents = agents,
        tools = tools,
        sparkles = sparkles,
        plus = plus,
        database = database,
        key = key,
        send_ic = send_ic,
        copy_ic = copy_ic,
        play_ic = play_ic,
        msg_circle = msg_circle,
        flask = flask,
        terminal = ic("terminal"),
    )
}
