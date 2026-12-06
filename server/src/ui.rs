//! The web UI, embedded directly in the Rust source as a raw string.
//! Glassmorphism, bold, sleek; chat + file panels with word-by-word streaming
//! animation and syntax highlighting. No separate frontend — pure Actix.

pub const INDEX: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>MOSH — Leader Brain</title>
<style>
  :root{
    --bg:#070b16; --bg2:#0c1224;
    --cyan:#22d3ee; --blue:#3b82f6; --violet:#8b5cf6; --green:#34d399; --amber:#fbbf24;
    --text:#eaf2ff; --muted:#8fa3c2; --faint:#5b6b88;
    --glass:rgba(255,255,255,.055); --glass-bd:rgba(255,255,255,.12);
    --glass-strong:rgba(255,255,255,.09);
    --shadow:0 18px 50px rgba(0,0,0,.45);
  }
  *{box-sizing:border-box}
  html,body{height:100%}
  body{
    margin:0; font-family:"SF Pro Display",-apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;
    color:var(--text); background:var(--bg); overflow:hidden;
    -webkit-font-smoothing:antialiased;
  }
  /* animated background blobs */
  .bg{position:fixed;inset:0;z-index:0;overflow:hidden;background:
     radial-gradient(1200px 800px at 80% -10%, rgba(59,130,246,.18), transparent 60%),
     radial-gradient(1000px 700px at -10% 110%, rgba(139,92,246,.16), transparent 60%),
     linear-gradient(180deg,var(--bg),var(--bg2));}
  .blob{position:absolute;border-radius:50%;filter:blur(70px);opacity:.5;animation:float 16s ease-in-out infinite}
  .b1{width:480px;height:480px;background:radial-gradient(circle,#22d3ee,transparent 70%);top:-120px;left:-80px}
  .b2{width:520px;height:520px;background:radial-gradient(circle,#8b5cf6,transparent 70%);bottom:-160px;right:-100px;animation-delay:-5s}
  .b3{width:380px;height:380px;background:radial-gradient(circle,#3b82f6,transparent 70%);top:40%;left:55%;animation-delay:-9s}
  @keyframes float{0%,100%{transform:translate(0,0) scale(1)}50%{transform:translate(40px,-30px) scale(1.12)}}

  .app{position:relative;z-index:1;height:100vh;display:grid;grid-template-columns:300px 1fr;gap:18px;padding:18px}
  .glass{background:var(--glass);border:1px solid var(--glass-bd);border-radius:22px;box-shadow:var(--shadow);backdrop-filter:blur(22px);-webkit-backdrop-filter:blur(22px)}

  /* sidebar */
  .sidebar{padding:26px 22px;display:flex;flex-direction:column;gap:18px;overflow:auto}
  .brand{display:flex;align-items:center;gap:12px}
  .logo{width:44px;height:44px;border-radius:13px;display:grid;place-items:center;font-weight:800;font-size:20px;color:#04121b;
    background:linear-gradient(135deg,var(--cyan),var(--blue));box-shadow:0 8px 24px rgba(34,211,238,.4)}
  .brand h1{font-size:22px;letter-spacing:3px;margin:0;font-weight:800}
  .brand small{display:block;color:var(--muted);letter-spacing:2px;font-size:10px;font-weight:600;margin-top:2px}
  .tagline{font-size:13px;color:var(--muted);line-height:1.5;border-left:2px solid var(--cyan);padding-left:12px}
  .status{display:flex;flex-direction:column;gap:10px}
  .status .row{display:flex;justify-content:space-between;align-items:center;font-size:12px;padding:9px 12px;border-radius:12px;background:rgba(255,255,255,.04);border:1px solid rgba(255,255,255,.07)}
  .status .row span:first-child{color:var(--muted)}
  .status .row b{font-weight:700;color:var(--text)}
  .dot{display:inline-block;width:8px;height:8px;border-radius:50%;background:var(--green);box-shadow:0 0 10px var(--green);margin-right:6px}
  .foot{margin-top:auto;font-size:11px;color:var(--faint);text-align:center;line-height:1.6}

  /* main */
  .main{display:flex;flex-direction:column;overflow:hidden}
  .topbar{display:flex;align-items:center;gap:10px;padding:16px 20px;border-bottom:1px solid rgba(255,255,255,.07)}
  .tab{padding:9px 18px;border-radius:12px;font-weight:700;font-size:14px;color:var(--muted);cursor:pointer;border:1px solid transparent;transition:.2s;background:none}
  .tab:hover{color:var(--text);background:rgba(255,255,255,.05)}
  .tab.active{color:#04121b;background:linear-gradient(135deg,var(--cyan),var(--blue));box-shadow:0 6px 18px rgba(34,211,238,.35)}
  .topbar .spacer{flex:1}
  .pill{font-size:11px;color:var(--muted);padding:6px 12px;border-radius:999px;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.08)}

  .view{flex:1;display:none;flex-direction:column;overflow:hidden}
  .view.active{display:flex}

  /* chat */
  .messages{flex:1;overflow-y:auto;padding:22px;display:flex;flex-direction:column;gap:14px}
  .msg{max-width:78%;display:flex;flex-direction:column;animation:rise .4s cubic-bezier(.2,.8,.2,1) both}
  .msg.user{align-self:flex-end;align-items:flex-end}
  .msg.assistant{align-self:flex-start;align-items:flex-start}
  @keyframes rise{from{opacity:0;transform:translateY(12px)}to{opacity:1;transform:none}}
  .bubble{padding:13px 16px;border-radius:18px;font-size:15px;line-height:1.6;white-space:pre-wrap;word-break:break-word}
  .msg.user .bubble{background:linear-gradient(135deg,var(--cyan),var(--blue));color:#04121b;font-weight:600;border-bottom-right-radius:5px}
  .msg.assistant .bubble{background:var(--glass-strong);border:1px solid var(--glass-bd);border-bottom-left-radius:5px}
  .who{font-size:11px;color:var(--faint);margin:0 6px 4px;letter-spacing:1px;font-weight:600}

  .word{display:inline-block;animation:wordIn .26s cubic-bezier(.2,.8,.2,1) both}
  .word.active{color:var(--cyan);text-shadow:0 0 14px rgba(34,211,238,.55)}
  @keyframes wordIn{from{opacity:0;transform:translateY(5px) scale(.96)}to{opacity:1;transform:none}}
  .typing span{display:inline-block;width:7px;height:7px;margin:0 2px;border-radius:50%;background:var(--cyan);animation:blink 1s infinite}
  .typing span:nth-child(2){animation-delay:.2s}
  .typing span:nth-child(3){animation-delay:.4s}
  @keyframes blink{0%,100%{opacity:.25;transform:translateY(0)}50%{opacity:1;transform:translateY(-3px)}}

  .composer{display:flex;gap:10px;padding:14px 18px;border-top:1px solid rgba(255,255,255,.07);align-items:flex-end}
  .composer textarea{flex:1;resize:none;height:48px;max-height:120px;padding:13px 15px;border-radius:14px;border:1px solid var(--glass-bd);
    background:rgba(255,255,255,.05);color:var(--text);font-size:15px;font-family:inherit;outline:none;backdrop-filter:blur(10px)}
  .composer textarea:focus{border-color:var(--cyan);box-shadow:0 0 0 3px rgba(34,211,238,.15)}
  .send{height:48px;padding:0 22px;border:none;border-radius:14px;font-weight:800;font-size:15px;color:#04121b;cursor:pointer;
    background:linear-gradient(135deg,var(--cyan),var(--blue));box-shadow:0 8px 22px rgba(34,211,238,.35);transition:.2s}
  .send:hover{transform:translateY(-2px);box-shadow:0 12px 28px rgba(34,211,238,.5)}
  .send:active{transform:translateY(0)}

  /* files */
  .files-wrap{flex:1;display:flex;gap:16px;padding:18px;overflow:hidden}
  .file-col{flex:1;display:flex;flex-direction:column;overflow:hidden}
  .file-col h3{margin:0 0 12px;font-size:13px;letter-spacing:1.5px;color:var(--muted);text-transform:uppercase}
  .file-input{display:flex;gap:8px;margin-bottom:12px}
  .file-input input{flex:1;padding:11px 14px;border-radius:12px;border:1px solid var(--glass-bd);background:rgba(255,255,255,.05);color:var(--text);font-size:14px;font-family:monospace;outline:none}
  .file-input input:focus{border-color:var(--cyan)}
  .file-input button{padding:0 16px;border:none;border-radius:12px;font-weight:700;color:#04121b;cursor:pointer;background:linear-gradient(135deg,var(--cyan),var(--blue))}
  .file-list{display:flex;flex-direction:column;gap:8px;overflow-y:auto}
  .file-item{text-align:left;padding:11px 14px;border-radius:12px;border:1px solid var(--glass-bd);background:rgba(255,255,255,.04);color:var(--text);
    font-family:monospace;font-size:13px;cursor:pointer;transition:.2s}
  .file-item:hover{background:rgba(34,211,238,.12);border-color:var(--cyan)}
  .file-view{flex:1;overflow:auto;padding:18px;border-radius:16px;background:rgba(2,6,16,.6);border:1px solid rgba(255,255,255,.08);
    font-family:"SF Mono",ui-monospace,Menlo,Consolas,monospace;font-size:14px;line-height:1.7;white-space:pre-wrap;word-break:break-word}
  .file-view.empty{display:grid;place-items:center;color:var(--faint);font-family:inherit}
  .fname{font-size:12px;color:var(--cyan);margin-bottom:10px;font-family:monospace;font-weight:700}

  .tok-kw{color:#c084fc} .tok-str{color:#86efac} .tok-com{color:#64748b;font-style:italic}
  .tok-num{color:#fbbf24} .tok-punct{color:#7dd3fc}

  /* agents view */
  .agents-wrap{flex:1;display:flex;gap:16px;padding:18px;overflow:hidden}
  .agent-col{flex:1;display:flex;flex-direction:column;overflow:hidden}
  .agent-col h3{margin:0 0 12px;font-size:13px;letter-spacing:1.5px;color:var(--muted);text-transform:uppercase}
  .agent-card{background:var(--glass-strong);border:1px solid var(--glass-bd);border-radius:16px;padding:18px;overflow-y:auto;flex:1}
  .agent-head{display:flex;align-items:center;gap:12px;padding-bottom:14px;border-bottom:1px solid rgba(255,255,255,.08)}
  .agent-ico{font-size:26px;width:46px;height:46px;display:grid;place-items:center;border-radius:12px;background:rgba(34,211,238,.12);border:1px solid rgba(34,211,238,.3)}
  .agent-name{font-size:16px;font-weight:800;letter-spacing:1px}
  .agent-sub{font-size:12px;color:var(--muted);margin-top:2px}
  .agent-state{margin-left:auto;font-size:11px;font-weight:700;padding:5px 10px;border-radius:999px;background:rgba(239,68,68,.15);color:#fca5a5;border:1px solid rgba(239,68,68,.4)}
  .agent-state.on{background:rgba(52,211,153,.15);color:#6ee7b7;border-color:rgba(52,211,153,.4)}
  .agent-meta{display:flex;flex-direction:column;gap:8px;padding:14px 0}
  .agent-meta .row{display:flex;justify-content:space-between;align-items:center;font-size:13px;padding:8px 12px;border-radius:10px;background:rgba(255,255,255,.04);border:1px solid rgba(255,255,255,.06)}
  .agent-meta .row span{color:var(--muted)}
  .agent-meta .row b{font-weight:700;color:var(--text);max-width:60%;text-align:right;word-break:break-all}
  .agent-meta .row b.mono{font-family:'SF Mono',ui-monospace,Menlo,monospace;font-size:12px}
  .agent-desc{font-size:13px;color:var(--muted);line-height:1.6;margin-top:12px}
  .agent-test{flex:1;display:flex;flex-direction:column;gap:12px;overflow:hidden}
  .agent-test textarea{resize:none;height:120px;padding:13px 15px;border-radius:14px;border:1px solid var(--glass-bd);background:rgba(255,255,255,.05);color:var(--text);font-size:14px;font-family:inherit;outline:none}
  .workforce{margin-top:16px;background:var(--glass-strong);border:1px solid var(--glass-bd);border-radius:16px;padding:18px;overflow-y:auto;flex:1;display:flex;flex-direction:column}
  .workforce-head{display:flex;flex-direction:column;gap:4px;margin-bottom:14px}
  .workforce-head h3{margin:0;font-size:14px;letter-spacing:1.5px;color:var(--text);text-transform:uppercase}
  .workforce-sub{margin:0;font-size:12px;color:var(--muted)}
  .workforce-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(190px,1fr));gap:12px;margin-bottom:14px}
  .wf-card{background:rgba(255,255,255,.04);border:1px solid rgba(255,255,255,.08);border-radius:12px;padding:14px;cursor:pointer;transition:.18s;outline:none}
  .wf-card:hover{border-color:rgba(34,211,238,.5);transform:translateY(-2px)}
  .wf-card.active{border-color:rgba(34,211,238,.8);background:rgba(34,211,238,.1);box-shadow:0 6px 20px rgba(34,211,238,.15)}
  .wf-ico{font-size:22px;width:40px;height:40px;display:grid;place-items:center;border-radius:10px;background:rgba(34,211,238,.12);border:1px solid rgba(34,211,238,.25);margin-bottom:10px}
  .wf-name{font-size:14px;font-weight:800;letter-spacing:.5px}
  .wf-role{font-size:11px;color:#38bdf8;margin-top:2px;text-transform:uppercase;letter-spacing:1px}
  .wf-desc{font-size:12px;color:var(--muted);margin-top:8px;line-height:1.5}
  .workforce-test{margin-top:auto;display:flex;flex-direction:column;gap:12px}
  .wt-head{display:flex;align-items:center;gap:10px}
  .wt-head b{font-size:15px;font-weight:800}
  .wt-head .agent-state{margin-left:auto}
  #wf-input{resize:none;height:100px;padding:13px 15px;border-radius:14px;border:1px solid var(--glass-bd);background:rgba(255,255,255,.05);color:var(--text);font-size:14px;font-family:inherit;outline:none}
  .agent-test textarea:focus{border-color:var(--cyan)}
  .agent-test input{padding:11px 14px;border-radius:12px;border:1px solid var(--glass-bd);background:rgba(255,255,255,.05);color:var(--text);font-size:14px;font-family:inherit;outline:none}
  .agent-test input:focus{border-color:var(--cyan)}
  .research-opts{display:flex;gap:10px}
  .research-opts input{flex:1}
  .research-opts select{padding:11px 12px;border-radius:12px;border:1px solid var(--glass-bd);background:rgba(2,6,16,.6);color:var(--text);font-size:14px;font-family:inherit;outline:none;cursor:pointer}
  .research-opts select:focus{border-color:var(--cyan)}
  .agent-reply{flex:1;overflow-y:auto;padding:16px;border-radius:14px;background:rgba(2,6,16,.6);border:1px solid rgba(255,255,255,.08);font-size:14px;line-height:1.6;white-space:pre-wrap;word-break:break-word}
  .agent-reply.empty{display:grid;place-items:center;color:var(--faint);text-align:center}
  .agent-reply.loading{color:var(--muted)}
  .agent-reply.error{color:#fca5a5}
  /* tools view */
  .tools-wrap{flex:1;display:flex;gap:16px;padding:18px;overflow:hidden}
  .tool-col{flex:1;display:flex;flex-direction:column;overflow:hidden}
  .tool-col h3{margin:0 0 12px;font-size:13px;letter-spacing:1.5px;color:var(--muted);text-transform:uppercase}
  .tool-list{flex:1;overflow-y:auto;display:flex;flex-direction:column;gap:10px;padding-right:4px}
  .tool-item{background:var(--glass-strong);border:1px solid var(--glass-bd);border-radius:14px;padding:14px;cursor:pointer;transition:border-color .2s ease,background .2s ease}
  .tool-item:hover{border-color:var(--cyan)}
  .tool-item.active{border-color:var(--cyan);background:rgba(34,211,238,.06)}
  .tool-item-head{display:flex;align-items:center;gap:8px;margin-bottom:4px}
  .tool-item-name{font-size:14px;font-weight:700}
  .tool-cat{margin-left:auto;font-size:10px;letter-spacing:1px;color:var(--muted);text-transform:uppercase;border:1px solid var(--glass-bd);padding:2px 7px;border-radius:999px}
  .tool-item-desc{font-size:12px;color:var(--muted);line-height:1.5}
  .tool-run{background:var(--glass-strong);border:1px solid var(--glass-bd);border-radius:16px;padding:18px;display:flex;flex-direction:column;gap:12px;flex:1;overflow:hidden}
  .tool-run-head{display:flex;align-items:center;gap:10px}
  .tool-run-head b{font-size:16px}
  .tool-id{margin-left:auto;font-size:12px;color:var(--cyan)}
  .tool-desc{font-size:13px;color:var(--muted);line-height:1.6}
  .tool-run textarea{resize:none;flex:1;min-height:120px;padding:13px 15px;border-radius:14px;border:1px solid var(--glass-bd);background:rgba(2,6,16,.6);color:var(--text);font-size:13px;font-family:'SF Mono',ui-monospace,Menlo,monospace;outline:none}
  .tool-run textarea:focus{border-color:var(--cyan)}
  .tool-run-btns{display:flex;gap:10px}
  .tool-run-btns .send.ghost{border-color:var(--glass-bd);color:var(--muted)}
  .mono{font-family:'SF Mono',ui-monospace,Menlo,monospace}

  ::-webkit-scrollbar{width:9px;height:9px}
  ::-webkit-scrollbar-thumb{background:rgba(255,255,255,.12);border-radius:9px}
  ::-webkit-scrollbar-thumb:hover{background:rgba(255,255,255,.2)}

  @media(max-width:760px){.app{grid-template-columns:1fr}.sidebar{display:none}}
</style>
</head>
<body>
<div class="bg"><div class="blob b1"></div><div class="blob b2"></div><div class="blob b3"></div></div>

<div class="app">
  <aside class="sidebar glass">
    <div class="brand">
      <div class="logo">P</div>
      <div><h1>MOSH</h1><small>LEADER BRAIN</small></div>
    </div>
    <div class="tagline">One brain. A growing workforce. One system. Chat with the brain, or ask for a file.</div>
    <div class="status">
      <div class="row"><span><span class="dot"></span>Groq keys</span><b id="st-keys">—</b></div>
      <div class="row"><span>Model</span><b id="st-model">—</b></div>
      <div class="row"><span>Database</span><b id="st-db">—</b></div>
    </div>
    <div class="foot">Actix-web · streaming SSE<br/>keys rotate apikey-1…5</div>
  </aside>

  <main class="main glass">
    <div class="topbar">
      <div class="tab active" data-view="chat">Chat</div>
      <div class="tab" data-view="files">Files</div>
      <div class="tab" data-view="agents">Agents</div>
      <div class="tab" data-view="tools">Tools</div>
      <div class="spacer"></div>
      <div class="pill">streaming · word-by-word</div>
    </div>

    <section class="view active" id="view-chat">
      <div class="messages" id="messages"></div>
      <div class="composer">
        <textarea id="chat-input" placeholder="Ask the Mosh brain anything…"></textarea>
        <button class="send" id="send-btn">Send</button>
      </div>
    </section>

    <section class="view" id="view-files">
      <div class="files-wrap">
        <div class="file-col">
          <h3>Request a file</h3>
          <div class="file-input">
            <input id="file-name" placeholder="example.rs" />
            <button id="open-file-btn">Open</button>
          </div>
          <h3 style="margin-top:14px">Available</h3>
          <div class="file-list" id="file-list"></div>
        </div>
        <div class="file-col">
          <h3>Display</h3>
          <div class="file-view empty" id="file-view">Open a file to see it streamed, highlighted and animated word by word.</div>
        </div>
      </div>
    </section>

    <section class="view" id="view-agents">
      <div class="agents-wrap">
        <div class="agent-col">
          <h3>Agents</h3>
          <div class="agent-card" id="agent-support">
            <div class="agent-head">
              <span class="agent-ico" aria-hidden="true">💬</span>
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
              <span class="agent-ico" aria-hidden="true">🔬</span>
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
            <button class="send" id="agent-send-btn">Generate reply</button>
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
            <button class="send" id="research-send-btn">Research</button>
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
            <button class="send" id="wf-run-btn">Run agent</button>
            <button class="send ghost" id="wf-sample-btn">Fill sample</button>
          </div>
          <div class="agent-reply empty" id="wf-reply">The agent's reply will appear here.</div>
        </div>
      </div>
    </section>

    <section class="view" id="view-tools">
      <div class="tools-wrap">
        <div class="tool-col">
          <h3>Tool ecosystem</h3>
          <div class="tool-list" id="tool-list"></div>
        </div>
        <div class="tool-col">
          <h3>Run a tool</h3>
          <div class="tool-run">
            <div class="tool-run-head">
              <b id="tool-name">—</b>
              <span class="tool-id mono" id="tool-id">—</span>
            </div>
            <p class="tool-desc" id="tool-desc">Select a tool to see its parameters.</p>
            <textarea id="tool-args" placeholder='Arguments as JSON, e.g. {"text":"hello world"}'></textarea>
            <div class="tool-run-btns">
              <button class="send" id="tool-run-btn">Run tool</button>
              <button class="send ghost" id="tool-sample-btn">Fill sample</button>
            </div>
            <div class="agent-reply empty" id="tool-result">The tool result will appear here.</div>
          </div>
        </div>
      </div>
    </section>
  </main>
</div>

<script>
const KEYWORDS=new Set(['fn','let','mut','const','use','async','await','pub','struct','impl','enum','match','if','else','for','while','return','true','false','null','move','ref','self','crate','mod','where','as','in','break','continue','static','trait','dyn']);
const $=id=>document.getElementById(id);
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const scrollBottom=()=>{const m=$('messages');m.scrollTop=m.scrollHeight;};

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

function appendWord(el,text,active){
  const s=document.createElement('span');
  s.className='word'+(active?' active':'');
  s.textContent=text;
  el.appendChild(s);
  if(active){el.querySelectorAll('.word.active').forEach(w=>w.classList.remove('active'));s.classList.add('active');}
  scrollBottom();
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
  const el=bub;let started=false;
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
          if(!started){started=true;el.classList.remove('typing');el.textContent='';}
          appendWord(el,data.word,true);
        }else if(data.type==='error'){
          el.classList.remove('typing');el.textContent='';appendWord(el,'⚠ '+data.error,false);
        }else if(data.type==='done'){
          el.classList.remove('typing');
        }
      }
    }
  }catch(e){
    el.classList.remove('typing');
    if(!el.textContent) appendWord(el,'⚠ '+e.message,false);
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
    // agents
    const sup=(j.agents&&j.agents.support)||{};
    const stateEl=$('agent-state');
    if(sup.enabled){
      stateEl.textContent='ONLINE';stateEl.classList.add('on');
    }else{
      stateEl.textContent='OFFLINE';stateEl.classList.remove('on');
    }
    $('ag-phone').textContent=sup.phone_number_id||'—';
    $('ag-graph').textContent=sup.graph_version||'—';
    $('ag-webhook').textContent=(sup.webhook_url?sup.webhook_url:'')+(sup.webhook_url?'':'/webhook/whatsapp');
    $('ag-conv').textContent=sup.conversations!=null?sup.conversations:'—';
    // research agent
    const res=(j.agents&&j.agents.research)||{};
    if(res.enabled){
      const rs=$('research-state');rs.textContent='ONLINE';rs.classList.add('on');
    }else{
      const rs=$('research-state');rs.textContent='OFFLINE';rs.classList.remove('on');
    }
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
  }catch(e){
    out.textContent='⚠ '+e.message;out.className='agent-reply error';
  }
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
  }catch(e){
    out.textContent='⚠ '+e.message;out.className='agent-reply error';
  }
}

// ---- Full Mosh Workforce ----
const WF_ICONS={coder:'💻',qa:'🧪',analyst:'📊',writer:'✍️',summarizer:'📋',translator:'🌐',explainer:'💡',operator:'⚙️',security:'🛡️',docs:'📚',support:'💬',research:'🔬'};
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
      c.innerHTML='<div class="wf-ico">'+(WF_ICONS[a.id]||'🤖')+'</div><div class="wf-name">'+a.name+'</div><div class="wf-role">'+a.role+'</div><div class="wf-desc">'+a.description+'</div>';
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
  json_tool:'{"json":"{\\"name\\":\\"Mosh\\",\\"agents\\":[\\\"support\\\",\\\"research\\\"]}","mode":"pretty"}',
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
  // mark active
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
  }catch(e){
    out.textContent='⚠ '+e.message;out.className='agent-reply error';
  }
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
  }catch(e){
    view.innerHTML='<span style="color:#f87171">⚠ '+e.message+'</span>';
  }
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
</script>
</body>
</html>"##;
