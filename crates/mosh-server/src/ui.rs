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

const STYLE: &str = include_str!("ui/style.css");

const SCRIPT: &str = include_str!("ui/app.js");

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
