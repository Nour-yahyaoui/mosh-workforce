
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
