//! Embedded `mosh-desk` UI served directly from Rust.
//!
//! Keeps the exact command-console design (`#0d1117`, sidebar + mobile bottom
//! nav, Chat / Agents / Tools / Files / Activity / Usage / Settings) with zero
//! TypeScript — adding skill file uploads, `/agents` GitHub permission + status,
//! sequential execution through local `/agents`, inline SVG integration/merge
//! topology shapes, and clean structured chats with live HTML artifact preview.

const ICONS_LIST: &[&str] = &[
    "brain",
    "message-circle",
    "file-text",
    "users",
    "wrench",
    "sparkles",
    "plus",
    "database",
    "key",
    "send",
    "copy",
    "play",
    "check",
    "circle-check",
    "circle-x",
    "chevron-right",
    "arrow-down",
    "code",
    "test-tube",
    "chart-bar",
    "pen-line",
    "list-checks",
    "globe",
    "lightbulb",
    "zap",
    "shield",
    "book",
    "bot",
    "flask-conical",
    "activity",
    "terminal",
    "refresh-cw",
    "settings",
    "trash-2",
    "upload",
    "eye",
];

fn ic(name: &str) -> String {
    actix_icons::get(name)
        .map(|i| i.svg().to_string())
        .unwrap_or_default()
}

fn ic_or(primary: &str, fallback: &str) -> String {
    let s = ic(primary);
    if s.is_empty() {
        ic(fallback)
    } else {
        s
    }
}

fn build_icons_json() -> String {
    let mut map = serde_json::Map::new();
    for name in ICONS_LIST {
        map.insert((*name).to_string(), serde_json::Value::String(ic(name)));
    }
    serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_string())
}

const STYLE: &str = r##"
:root {
  --bg: #0d1117;
  --bg-2: #0f141c;
  --surface: #161b22;
  --surface-2: #1c2330;
  --surface-3: #222b3a;
  --border: #2d3441;
  --border-light: #3a4252;
  --text: #e6edf3;
  --muted: #8b949e;
  --faint: #6b7280;
  --accent: #2dd4bf;
  --accent-hover: #5eead4;
  --accent-dim: #134e4a;
  --blue: #60a5fa;
  --purple: #c084fc;
  --danger: #f87171;
  --danger-bg: #3f1d1d;
  --success: #4ade80;
  --success-bg: #14351f;
  --warn: #fbbf24;
  --radius: 10px;
  --radius-sm: 6px;
  --radius-lg: 14px;
  --mono: ui-monospace, "SF Mono", Menlo, Consolas, monospace;
  --sans: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
}
* { box-sizing: border-box; margin: 0; padding: 0; }
html, body { height: 100%; }
body {
  font-family: var(--sans);
  color: var(--text);
  background: var(--bg);
  overflow: hidden;
  -webkit-font-smoothing: antialiased;
}
svg { width: 1em; height: 1em; display: inline-block; vertical-align: middle; flex-shrink: 0; }

.app { display: grid; grid-template-columns: 240px 1fr; height: 100vh; overflow: hidden; }

.sidebar {
  background: var(--bg-2);
  border-right: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  overflow-y: auto;
  min-height: 0;
  padding: 18px 16px;
}
.brand { display: flex; align-items: center; gap: 10px; margin-bottom: 14px; }
.logo {
  width: 36px; height: 36px; border-radius: 8px;
  display: grid; place-items: center;
  background: var(--accent); color: #062e28; font-size: 19px; flex-shrink: 0;
}
.brand h1 { font-size: 17px; font-weight: 800; letter-spacing: 2px; }
.brand small { font-size: 9px; color: var(--accent); letter-spacing: 1.6px; font-weight: 700; }
.tagline {
  font-size: 11px; color: var(--muted); line-height: 1.5;
  padding: 9px 11px; background: var(--surface); border: 1px solid var(--border);
  border-radius: var(--radius-sm); margin-bottom: 12px;
}
.nav { display: flex; flex-direction: column; gap: 3px; margin-top: 4px; }
.nav-item {
  display: flex; align-items: center; gap: 9px; padding: 9px 11px;
  font-size: 13px; font-weight: 600; color: var(--muted);
  border-radius: var(--radius-sm); cursor: pointer; background: none; border: none;
  text-align: left; font-family: inherit; transition: color .15s, background .15s;
}
.nav-item:hover { color: var(--text); background: var(--surface); }
.nav-item.active { color: var(--accent); background: var(--surface-2); }
.nav-badge {
  margin-left: auto; font-size: 10px; font-family: var(--mono);
  padding: 1px 6px; border-radius: 999px; background: var(--surface-3); color: var(--muted);
}
.foot {
  margin-top: auto; padding-top: 12px; font-size: 10px; color: var(--faint);
  text-align: center; line-height: 1.55; border-top: 1px solid var(--border); overflow-wrap: anywhere;
}

.main { display: flex; flex-direction: column; min-width: 0; min-height: 0; overflow: hidden; background: var(--bg); }
.topbar {
  display: flex; align-items: center; gap: 10px; padding: 12px 18px;
  border-bottom: 1px solid var(--border); background: var(--bg-2); flex-shrink: 0;
}
.topbar h2 { font-size: 15px; font-weight: 700; }
.topbar .spacer { flex: 1; }
.pill {
  font-size: 11px; color: var(--muted); padding: 5px 11px; border-radius: 999px;
  background: var(--surface); border: 1px solid var(--border);
  display: flex; align-items: center; gap: 6px;
}
.pill .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--faint); }
.pill.online .dot { background: var(--success); }
.pill.offline .dot { background: var(--danger); }

.view { flex: 1; display: none; flex-direction: column; overflow: hidden; min-height: 0; padding: 16px; }
.view.active { display: flex; }
.view.chat-view { padding: 0; flex-direction: row; position: relative; }

.row { display: flex; align-items: center; gap: 8px; }
textarea, input, select {
  font-family: var(--sans); font-size: 13px; color: var(--text);
  background: var(--surface); border: 1px solid var(--border);
  border-radius: var(--radius); padding: 10px 12px; outline: none; width: 100%;
}
textarea::placeholder, input::placeholder { color: var(--faint); }
textarea:focus, input:focus, select:focus { border-color: var(--accent); }
textarea { resize: vertical; line-height: 1.5; }

button.btn {
  padding: 9px 15px; border: none; border-radius: var(--radius);
  font-weight: 700; font-size: 13px; font-family: inherit; cursor: pointer;
  background: var(--accent); color: #062e28;
  display: inline-flex; align-items: center; gap: 6px;
  transition: background .15s; white-space: nowrap;
}
button.btn:hover { background: var(--accent-hover); }
button.btn:disabled { opacity: .5; cursor: not-allowed; }
button.btn.sm { padding: 6px 11px; font-size: 12px; border-radius: var(--radius-sm); }
button.btn.ghost { background: var(--surface-2); color: var(--muted); border: 1px solid var(--border); }
button.btn.ghost:hover { color: var(--text); border-color: var(--border-light); }
button.btn.danger { background: var(--danger-bg); color: var(--danger); border: 1px solid var(--danger); }

.card { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius-lg); padding: 16px; }
.card h3 {
  font-size: 12px; letter-spacing: 1.5px; text-transform: uppercase;
  color: var(--muted); margin-bottom: 10px; display: flex; align-items: center; gap: 7px;
}
.status-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(145px, 1fr)); gap: 8px; }
.stat { padding: 10px 12px; background: var(--bg-2); border: 1px solid var(--border); border-radius: var(--radius-sm); }
.stat .k { font-size: 10px; letter-spacing: 1px; text-transform: uppercase; color: var(--muted); }
.stat .v { font-size: 14px; font-weight: 700; margin-top: 3px; word-break: break-all; }

.tag {
  display: inline-flex; align-items: center; gap: 4px;
  font-size: 10px; padding: 2px 8px; border-radius: 999px;
  background: var(--surface-3); color: var(--muted); border: 1px solid var(--border);
}
.tag.accent { color: var(--accent); border-color: var(--accent-dim); background: rgba(45, 212, 191, 0.08); }
.tag.ok { color: var(--success); border-color: var(--success-bg); background: rgba(74, 222, 128, 0.08); }
.tag.warn { color: var(--warn); border-color: rgba(251, 191, 36, 0.35); }

/* ---- Chat view layout ---- */
.chat-list {
  width: 250px; display: flex; flex-direction: column;
  background: var(--bg-2); border-right: 1px solid var(--border);
  min-height: 0; flex-shrink: 0;
}
.chat-list-head {
  display: flex; align-items: center; justify-content: space-between;
  padding: 13px 14px 10px; border-bottom: 1px solid var(--border); flex-shrink: 0;
}
.chat-list-title { font-weight: 700; font-size: 13px; letter-spacing: .4px; display: flex; align-items: center; gap: 6px; }
.chat-list-items { flex: 1; overflow-y: auto; padding: 8px; display: flex; flex-direction: column; gap: 4px; min-height: 0; }
.chat-list-empty { padding: 16px 10px; font-size: 12px; color: var(--faint); text-align: center; line-height: 1.5; }
.chat-item {
  display: flex; align-items: center; gap: 8px; width: 100%; text-align: left;
  background: transparent; border: 1px solid transparent; border-radius: var(--radius-sm);
  padding: 9px 10px; cursor: pointer; color: var(--text); font-family: inherit;
  transition: background .12s, border-color .12s;
}
.chat-item:hover { background: var(--surface); }
.chat-item.active { background: var(--surface-2); border-color: var(--border-light); }
.chat-item-main { display: flex; flex-direction: column; gap: 2px; min-width: 0; flex: 1; }
.chat-item-title { font-size: 13px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.chat-item-sub { font-size: 11px; color: var(--faint); }
.chat-item-del {
  flex-shrink: 0; display: grid; place-items: center; width: 25px; height: 25px;
  border-radius: var(--radius-sm); color: var(--faint); cursor: pointer;
}
.chat-item-del:hover { color: var(--danger); background: var(--danger-bg); }
.chat-overlay { display: none; }

.chat-main { flex: 1; display: flex; flex-direction: column; min-width: 0; min-height: 0; }
.chat-header {
  display: flex; align-items: center; gap: 10px; padding: 10px 16px;
  border-bottom: 1px solid var(--border); background: var(--bg); flex-shrink: 0;
}
.chat-header-title { font-weight: 700; font-size: 14px; flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.chat-header-meta { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--muted); }
.icon-btn {
  display: grid; place-items: center; width: 32px; height: 32px;
  border-radius: var(--radius-sm); border: 1px solid var(--border);
  background: var(--surface); color: var(--text); cursor: pointer; flex-shrink: 0;
}
.icon-btn:hover { background: var(--surface-2); border-color: var(--border-light); }
.chat-menu-btn { display: none; flex-direction: column; gap: 3px; }
.hamburger { display: block; width: 15px; height: 2px; background: var(--text); border-radius: 2px; }

/* ---- Clearer, nicer messages ---- */
.messages {
  flex: 1; overflow-y: auto; padding: 18px 22px;
  display: flex; flex-direction: column; gap: 16px; min-height: 0;
}
.msg { max-width: 86%; display: flex; flex-direction: column; gap: 5px; animation: rise .22s ease both; }
.msg.user { align-self: flex-end; align-items: flex-end; }
.msg.assistant { align-self: flex-start; align-items: flex-start; width: 100%; max-width: 92%; }
@keyframes rise { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: none; } }

.msg-meta {
  display: flex; align-items: center; gap: 8px; padding: 0 4px;
  font-size: 10px; color: var(--faint); letter-spacing: .8px; font-weight: 700; text-transform: uppercase;
}
.msg-meta .role-pill {
  padding: 2px 7px; border-radius: 999px; background: var(--surface-2);
  border: 1px solid var(--border); color: var(--muted);
}
.msg.user .msg-meta .role-pill { color: var(--accent); border-color: var(--accent-dim); }
.msg-copy-btn {
  background: none; border: none; color: var(--faint); cursor: pointer;
  font-size: 11px; display: inline-flex; align-items: center; gap: 4px; padding: 1px 5px;
  border-radius: 4px; text-transform: none; letter-spacing: 0; font-weight: 500;
}
.msg-copy-btn:hover { color: var(--accent); background: var(--surface-2); }

.bubble {
  padding: 12px 16px; border-radius: 12px; font-size: 14px; line-height: 1.65; word-break: break-word;
}
.msg.user .bubble {
  background: linear-gradient(135deg, #2dd4bf, #14b8a6);
  color: #042f2e; font-weight: 500; border-bottom-right-radius: 4px;
}
.msg.assistant .bubble {
  background: var(--surface); border: 1px solid var(--border); border-bottom-left-radius: 4px; width: 100%;
}

.skill-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 4px; }
.skill-chip {
  display: inline-flex; align-items: center; gap: 6px;
  padding: 4px 10px; border-radius: 999px; font-size: 11px; font-family: var(--mono);
  background: rgba(45, 212, 191, 0.12); color: var(--accent); border: 1px solid var(--accent-dim);
}
.skill-chip button {
  background: none; border: none; color: inherit; cursor: pointer; font-weight: 700; font-size: 13px; line-height: 1;
}

/* ---- Orchestration & SVG Topology Card ---- */
.orch-card {
  width: 100%; background: var(--surface); border: 1px solid var(--border);
  border-radius: var(--radius-lg); overflow: hidden; box-shadow: 0 8px 24px rgba(0,0,0,0.22);
}
.orch-head {
  padding: 12px 16px; background: var(--surface-2); border-bottom: 1px solid var(--border);
  display: flex; flex-direction: column; gap: 8px;
}
.orch-head-top { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.stage-badge {
  font-size: 10px; font-weight: 700; letter-spacing: 1px; text-transform: uppercase;
  padding: 3px 9px; border-radius: 999px; background: var(--surface-3); color: var(--muted); border: 1px solid var(--border);
}
.stage-proposal { color: var(--warn); border-color: var(--warn); }
.stage-downloading { color: var(--accent); border-color: var(--accent); }
.stage-running { color: var(--blue); border-color: var(--blue); }
.stage-merging { color: var(--purple); border-color: var(--purple); }
.stage-ready { color: var(--success); border-color: var(--success); }
.stage-cancelled, .stage-error { color: var(--danger); border-color: var(--danger); }

.progress { height: 5px; background: var(--bg-2); border-radius: 999px; overflow: hidden; border: 1px solid var(--border); }
.progress-bar { height: 100%; background: linear-gradient(90deg, var(--accent), var(--blue)); transition: width .35s ease; }

.svg-topology-wrap {
  padding: 12px 14px; background: #0b0f15; border-bottom: 1px solid var(--border);
  overflow-x: auto;
}
.svg-topology-wrap svg {
  width: 100%; min-width: 560px; height: auto; display: block;
}
@keyframes dashFlow {
  to { stroke-dashoffset: -16; }
}
.svg-flow-active {
  stroke-dasharray: 5 3;
  animation: dashFlow 0.75s linear infinite;
}

.orch-body { padding: 14px 16px; display: flex; flex-direction: column; gap: 12px; }
.orch-plan-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 8px; }
.orch-agent-box {
  padding: 10px 12px; border-radius: var(--radius-sm); background: var(--bg-2);
  border: 1px solid var(--border); display: flex; flex-direction: column; gap: 4px;
}
.orch-agent-box.running { border-color: var(--blue); background: rgba(96, 165, 250, 0.06); }
.orch-agent-box.done { border-color: rgba(74, 222, 128, 0.4); }
.orch-agent-top { display: flex; align-items: center; gap: 6px; font-size: 12px; font-weight: 700; }
.orch-agent-task { font-size: 11px; color: var(--muted); line-height: 1.45; }
.orch-mechanics { display: flex; flex-wrap: wrap; gap: 4px; margin-top: 3px; }
.mech-pill {
  font-size: 9.5px; font-family: var(--mono); padding: 2px 6px;
  border-radius: 4px; background: var(--surface-2); color: var(--faint); border: 1px solid var(--border);
}
.mech-pill.active { color: var(--accent); border-color: var(--accent); }

.perm-banner {
  padding: 11px 13px; border-radius: var(--radius-sm);
  background: rgba(251, 191, 36, 0.07); border: 1px solid rgba(251, 191, 36, 0.35);
  font-size: 12.5px; line-height: 1.55; color: var(--text);
}
.perm-banner.ready-local {
  background: rgba(45, 212, 191, 0.07); border-color: var(--accent-dim);
}

.build-log {
  display: flex; flex-direction: column; gap: 4px; max-height: 185px; overflow-y: auto;
  padding: 8px; background: var(--bg-2); border: 1px solid var(--border); border-radius: var(--radius-sm);
}
.log-line {
  display: flex; gap: 8px; font-size: 11.5px; font-family: var(--mono); line-height: 1.45;
  padding: 3px 6px; border-radius: 4px;
}
.log-kind { flex-shrink: 0; min-width: 78px; font-size: 9.5px; text-transform: uppercase; color: var(--muted); font-weight: 700; }
.log-download .log-kind { color: var(--accent); }
.log-gateway .log-kind { color: var(--blue); }
.log-merge .log-kind { color: var(--purple); }
.log-ok .log-kind { color: var(--success); }
.log-warn .log-kind { color: var(--danger); }

.artifacts-bar {
  display: flex; flex-wrap: wrap; align-items: center; gap: 8px;
  padding: 10px 12px; background: var(--bg-2); border: 1px solid var(--border); border-radius: var(--radius-sm);
}
.artifact-preview-frame {
  width: 100%; height: 340px; border: 1px solid var(--border);
  border-radius: var(--radius); background: #fff; margin-top: 8px;
}

details.agent-output-acc {
  border: 1px solid var(--border); border-radius: var(--radius-sm); background: var(--bg-2); overflow: hidden;
}
details.agent-output-acc summary {
  padding: 8px 12px; cursor: pointer; font-size: 12px; font-weight: 700;
  display: flex; align-items: center; gap: 8px; background: var(--surface-2); user-select: none;
}
details.agent-output-acc .acc-body { padding: 12px 14px; border-top: 1px solid var(--border); }

/* ---- Composer ---- */
.composer-wrap {
  border-top: 1px solid var(--border); background: var(--bg-2);
  padding: 10px 18px 14px; display: flex; flex-direction: column; gap: 8px; flex-shrink: 0;
}
.composer { display: flex; gap: 10px; align-items: flex-end; }
.composer textarea { height: 50px; max-height: 140px; flex: 1; }
.composer-actions { display: flex; gap: 7px; align-items: center; }

.chat-welcome {
  margin: auto; max-width: 560px; text-align: center; padding: 28px 18px;
  display: flex; flex-direction: column; align-items: center; gap: 12px;
}
.chat-welcome h3 { font-size: 17px; font-weight: 700; }
.chat-welcome p { font-size: 13px; color: var(--muted); line-height: 1.6; }
.quick-prompts { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; margin-top: 4px; }
.quick-chip {
  padding: 7px 12px; border-radius: 999px; font-size: 12px; cursor: pointer;
  background: var(--surface); border: 1px solid var(--border); color: var(--text); font-family: inherit;
}
.quick-chip:hover { border-color: var(--accent); color: var(--accent); }

/* ---- Markdown ---- */
.md { font-size: 13.8px; line-height: 1.65; word-break: break-word; }
.md > :first-child { margin-top: 0; }
.md > :last-child { margin-bottom: 0; }
.md p { margin: 0 0 10px; }
.md h1, .md h2, .md h3, .md h4 { font-weight: 700; line-height: 1.3; margin: 13px 0 7px; color: var(--text); }
.md h1 { font-size: 17px; }
.md h2 { font-size: 15.5px; }
.md h3 { font-size: 14px; color: var(--accent); }
.md ul, .md ol { margin: 0 0 10px; padding-left: 22px; }
.md li { margin: 3px 0; }
.md code {
  font-family: var(--mono); font-size: 12px; background: var(--surface-3);
  color: var(--accent); padding: 1px 6px; border-radius: 5px; border: 1px solid var(--border);
}
.md pre {
  margin: 0 0 10px; padding: 11px 13px; background: #0a0e14;
  border: 1px solid var(--border); border-radius: var(--radius-sm);
  overflow-x: auto; font-size: 12px; line-height: 1.5; position: relative;
}
.md pre code { background: none; border: none; padding: 0; color: var(--text); }
.md table { width: 100%; border-collapse: collapse; margin: 0 0 10px; font-size: 12.5px; display: block; overflow-x: auto; }
.md th, .md td { text-align: left; padding: 6px 10px; border: 1px solid var(--border); }
.md th { background: var(--surface-2); font-weight: 700; }

.typing span {
  display: inline-block; width: 6px; height: 6px; margin: 0 2px;
  border-radius: 50%; background: var(--accent); animation: blink 1s infinite;
}
.typing span:nth-child(2) { animation-delay: .2s; }
.typing span:nth-child(3) { animation-delay: .4s; }
@keyframes blink { 0%, 100% { opacity: .25; } 50% { opacity: 1; } }

/* ---- Split & lists (Agents, Tools, Files, Activity, Usage, Settings) ---- */
.split { flex: 1; display: flex; gap: 14px; overflow: hidden; min-height: 0; }
.col { flex: 1; display: flex; flex-direction: column; overflow: hidden; min-width: 0; min-height: 0; }
.list { display: flex; flex-direction: column; gap: 7px; overflow-y: auto; min-height: 0; padding-right: 4px; }
.list-item {
  text-align: left; padding: 11px 13px; border-radius: var(--radius);
  border: 1px solid var(--border); background: var(--surface); color: var(--text);
  cursor: pointer; font-size: 13px; font-family: inherit; width: 100%;
}
.list-item:hover { border-color: var(--accent); }
.list-item.active { border-color: var(--accent); background: var(--surface-2); }
.li-head { display: flex; align-items: center; gap: 8px; margin-bottom: 3px; }
.li-name { font-weight: 700; }
.li-cat {
  margin-left: auto; font-size: 9px; letter-spacing: 1px; color: var(--muted);
  text-transform: uppercase; border: 1px solid var(--border); padding: 2px 7px; border-radius: 999px;
}
.li-desc { font-size: 11px; color: var(--muted); line-height: 1.4; }

.reply {
  flex: 1; overflow-y: auto; padding: 13px; border-radius: var(--radius);
  background: var(--bg-2); border: 1px solid var(--border);
  font-size: 13px; line-height: 1.6; white-space: pre-wrap; word-break: break-word; min-height: 0;
}
.reply.empty { display: grid; place-items: center; color: var(--faint); text-align: center; }
.reply.error { color: var(--danger); }

.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(175px, 1fr)); gap: 9px; overflow-y: auto; min-height: 0; }
.wf-card {
  background: var(--bg-2); border: 1px solid var(--border); border-radius: var(--radius);
  padding: 11px; cursor: pointer; text-align: left; font-family: inherit; color: var(--text);
}
.wf-card:hover, .wf-card.active { border-color: var(--accent); background: var(--surface-2); }
.wf-name { font-size: 13px; font-weight: 700; }
.wf-role { font-size: 9px; color: var(--accent); margin-top: 2px; text-transform: uppercase; letter-spacing: 1px; }
.wf-desc { font-size: 11px; color: var(--muted); margin-top: 5px; line-height: 1.4; }

.field { display: flex; flex-direction: column; gap: 5px; margin-bottom: 12px; }
.field label { font-size: 11px; letter-spacing: 1px; text-transform: uppercase; color: var(--muted); }
.field .hint { font-size: 11px; color: var(--faint); }

.table-wrap { flex: 1; overflow: auto; border: 1px solid var(--border); border-radius: var(--radius); min-height: 0; }
table.act { width: 100%; border-collapse: collapse; font-size: 12px; }
table.act th, table.act td { text-align: left; padding: 9px 12px; border-bottom: 1px solid var(--border); }
table.act th { background: var(--surface-2); font-size: 10px; letter-spacing: 1px; text-transform: uppercase; color: var(--muted); position: sticky; top: 0; }
table.act td.ts { font-family: var(--mono); color: var(--muted); white-space: nowrap; }
table.act td.user { font-weight: 700; color: var(--accent); }
table.act td.action { font-family: var(--mono); }

.bottom-nav { display: none; }
::-webkit-scrollbar { width: 8px; height: 8px; }
::-webkit-scrollbar-thumb { background: var(--border-light); border-radius: 4px; }

@media (max-width: 760px) {
  .app { grid-template-columns: 1fr; height: 100dvh; }
  .sidebar { display: none; }
  .split { flex-direction: column; }
  .chat-list {
    position: absolute; top: 0; bottom: 0; left: 0; width: min(82vw, 310px);
    z-index: 40; transform: translateX(-105%); transition: transform .22s ease;
  }
  .chat-list.open { transform: translateX(0); }
  .chat-overlay.open { display: block; position: absolute; inset: 0; background: rgba(0,0,0,.5); z-index: 30; }
  .chat-menu-btn { display: flex; }
  .bottom-nav {
    display: flex; position: fixed; bottom: 0; left: 0; right: 0; z-index: 50;
    background: var(--bg-2); border-top: 1px solid var(--border); padding: 6px 4px; justify-content: space-around;
  }
  .bottom-nav-item {
    flex: 1; display: flex; flex-direction: column; align-items: center; gap: 3px;
    padding: 6px 2px; border: none; background: transparent; color: var(--faint); font-size: 10px; font-weight: 600; cursor: pointer;
  }
  .bottom-nav-item.active { color: var(--accent); }
  .main { padding-bottom: 60px; }
}
"##;

const SCRIPT: &str = r##"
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

// Lightweight, safe Markdown renderer supporting fenced code blocks, tables, headings & lists.
function renderMarkdown(raw) {
  if (!raw) return '';
  const blocks = [];
  let text = String(raw).replace(/```([a-zA-Z0-9_-]*)\n([\s\S]*?)```/g, (_, lang, code) => {
    const idx = blocks.length;
    const cleanLang = esc(lang || 'code');
    blocks.push(
      `<pre><div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px;font-size:10px;color:var(--muted)"><span>${cleanLang}</span><button class="msg-copy-btn" onclick="copyCodeBlock(this)">Copy</button></div><code>${esc(code.replace(/\n$/, ''))}</code></pre>`
    );
    return `\u0000CODEBLOCK_${idx}\u0000`;
  });

  const lines = text.split('\n');
  const out = [];
  let inList = false;
  let inTable = false;

  const inlineFmt = (s) =>
    esc(s)
      .replace(/`([^`]+)`/g, '<code>$1</code>')
      .replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>')
      .replace(/\*([^*]+)\*/g, '<em>$1</em>');

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const codeMatch = line.match(/^\u0000CODEBLOCK_(\d+)\u0000$/);
    if (codeMatch) {
      if (inList) { out.push('</ul>'); inList = false; }
      if (inTable) { out.push('</tbody></table>'); inTable = false; }
      out.push(blocks[Number(codeMatch[1])]);
      continue;
    }
    if (line.trim().startsWith('|') && line.trim().endsWith('|')) {
      const cells = line.trim().slice(1, -1).split('|').map((c) => c.trim());
      if (cells.every((c) => /^[-:]+$/.test(c))) continue;
      if (!inTable) {
        if (inList) { out.push('</ul>'); inList = false; }
        inTable = true;
        out.push('<table><thead><tr>' + cells.map((c) => `<th>${inlineFmt(c)}</th>`).join('') + '</tr></thead><tbody>');
      } else {
        out.push('<tr>' + cells.map((c) => `<td>${inlineFmt(c)}</td>`).join('') + '</tr>');
      }
      continue;
    } else if (inTable) {
      out.push('</tbody></table>');
      inTable = false;
    }

    if (/^###\s+/.test(line)) {
      if (inList) { out.push('</ul>'); inList = false; }
      out.push(`<h3>${inlineFmt(line.replace(/^###\s+/, ''))}</h3>`);
    } else if (/^##\s+/.test(line)) {
      if (inList) { out.push('</ul>'); inList = false; }
      out.push(`<h2>${inlineFmt(line.replace(/^##\s+/, ''))}</h2>`);
    } else if (/^#\s+/.test(line)) {
      if (inList) { out.push('</ul>'); inList = false; }
      out.push(`<h1>${inlineFmt(line.replace(/^#\s+/, ''))}</h1>`);
    } else if (/^[-*]\s+/.test(line.trim())) {
      if (!inList) { inList = true; out.push('<ul>'); }
      out.push(`<li>${inlineFmt(line.trim().replace(/^[-*]\s+/, ''))}</li>`);
    } else if (line.trim() === '') {
      if (inList) { out.push('</ul>'); inList = false; }
    } else {
      if (inList) { out.push('</ul>'); inList = false; }
      out.push(`<p>${inlineFmt(line)}</p>`);
    }
  }
  if (inList) out.push('</ul>');
  if (inTable) out.push('</tbody></table>');

  let html = out.join('');
  html = html.replace(/\u0000CODEBLOCK_(\d+)\u0000/g, (_, idx) => blocks[Number(idx)]);
  return `<div class="md">${html}</div>`;
}

window.copyCodeBlock = function(btn) {
  const pre = btn.closest('pre');
  const code = pre ? pre.querySelector('code')?.textContent || '' : '';
  navigator.clipboard?.writeText(code);
  btn.textContent = 'Copied ✓';
  setTimeout(() => { btn.textContent = 'Copy'; }, 1200);
};

window.copyRawText = function(encoded) {
  try {
    navigator.clipboard?.writeText(decodeURIComponent(encoded));
  } catch {}
};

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
  const skillStroke = skillCount > 0 ? '#2dd4bf' : '#3a4252';
  paths += `<path d="M 94,${midY - 28} C 118,${midY - 28} 118,${midY + 6} 142,${midY + 6}" fill="none" stroke="${skillStroke}" stroke-width="1.7" ${skillCount > 0 && isRunning ? 'class="svg-flow-active"' : ''}/>`;
  paths += `<path d="M 94,${midY + 34} C 118,${midY + 34} 118,${midY + 16} 142,${midY + 16}" fill="none" stroke="#60a5fa" stroke-width="1.7" ${isRunning ? 'class="svg-flow-active"' : ''}/>`;

  // Desk (/agents) <-> Mosh Brain vertical link
  paths += `<line x1="196" y1="54" x2="196" y2="${midY - 12}" stroke="#2dd4bf" stroke-width="1.8" stroke-dasharray="4 3" ${isRunning ? 'class="svg-flow-active"' : ''}/>`;

  agents.forEach((ag, i) => {
    const y = agentY(i);
    const st = ag.status || 'pending';
    let stroke = '#3a4252';
    let fill = '#161b22';
    let dot = '#6b7280';
    let badge = ag.installed_now ? '/agents ✓' : 'GH ↓';
    if (st === 'downloading') { stroke = '#fbbf24'; dot = '#fbbf24'; badge = 'GitHub ↓'; }
    else if (st === 'ready_local') { stroke = '#2dd4bf'; dot = '#2dd4bf'; badge = '/agents ✓'; }
    else if (st === 'running') { stroke = '#60a5fa'; fill = '#1a2536'; dot = '#60a5fa'; badge = ag.active_phase || 'running'; }
    else if (st === 'done') { stroke = '#4ade80'; fill = '#132a1e'; dot = '#4ade80'; badge = 'merged ✓'; }
    else if (st === 'error') { stroke = '#f87171'; dot = '#f87171'; badge = 'error'; }

    const edgeActive = st === 'running' || st === 'downloading';
    // Gateway /agents <-> Agent capsule
    paths += `<path d="M 250,${midY + 10} C 280,${midY + 10} 280,${y} 308,${y}" fill="none" stroke="${stroke}" stroke-width="1.7" ${edgeActive ? 'class="svg-flow-active"' : ''}/>`;

    // Sequential step arrow from agent i -> i+1
    if (i + 1 < agents.length) {
      const yNext = agentY(i + 1);
      paths += `<line x1="382" y1="${y + 16}" x2="382" y2="${yNext - 16}" stroke="#3a4252" stroke-width="1.3" stroke-dasharray="2 2"/>`;
    }

    // Agent capsule -> Merge junction Bezier
    const mergeStroke = st === 'done' || isReady ? '#4ade80' : st === 'running' ? '#c084fc' : '#2d3441';
    paths += `<path d="M 456,${y} C 495,${y} 495,${midY + 10} 528,${midY + 10}" fill="none" stroke="${mergeStroke}" stroke-width="1.8" ${st === 'running' || run.stage === 'merging' ? 'class="svg-flow-active"' : ''}/>`;

    agentShapes += `
      <g transform="translate(308, ${y - 16})">
        <rect width="148" height="32" rx="8" fill="${fill}" stroke="${stroke}" stroke-width="1.5"/>
        <circle cx="13" cy="16" r="4.5" fill="${dot}"/>
        <text x="24" y="14" fill="#e6edf3" font-size="10" font-weight="700" font-family="sans-serif">${i + 1}. ${esc(ag.id)}</text>
        <text x="24" y="25" fill="#8b949e" font-size="8.5" font-family="monospace">${esc(badge)}</text>
      </g>`;
  });

  // Skill direct merge arc into Merge node when skills are attached
  if (skillCount > 0) {
    paths += `<path d="M 56,${midY - 44} C 220,6 440,6 544,${midY - 6}" fill="none" stroke="rgba(45,212,191,0.45)" stroke-width="1.3" stroke-dasharray="3 3"/>`;
  }

  const mergeColor = isReady ? '#4ade80' : run.stage === 'merging' ? '#c084fc' : '#3a4252';
  const outStroke = isReady ? '#4ade80' : '#2d3441';
  const artCount = (run.artifacts || []).length;

  return `
  <svg viewBox="0 0 680 ${height}" role="img" aria-label="Mosh Desk integration and merge diagram">
    <defs>
      <linearGradient id="brainGrad" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0%" stop-color="#2dd4bf" stop-opacity="0.28"/>
        <stop offset="100%" stop-color="#60a5fa" stop-opacity="0.18"/>
      </linearGradient>
    </defs>

    ${paths}

    <!-- Skill Hexagon Shape -->
    <g transform="translate(18, ${midY - 46})">
      <polygon points="14,0 62,0 76,18 62,36 14,36 0,18" fill="#161b22" stroke="${skillStroke}" stroke-width="1.5"/>
      <text x="38" y="16" text-anchor="middle" fill="#2dd4bf" font-size="9" font-weight="700" font-family="sans-serif">SKILLS</text>
      <text x="38" y="27" text-anchor="middle" fill="#8b949e" font-size="8.5" font-family="monospace">${skillCount} file${skillCount === 1 ? '' : 's'}</text>
    </g>

    <!-- Local Memory Cylinder/Stack Shape -->
    <g transform="translate(18, ${midY + 16})">
      <rect x="2" y="6" width="72" height="28" rx="6" fill="#161b22" stroke="#60a5fa" stroke-width="1.4"/>
      <ellipse cx="38" cy="6" rx="36" ry="5" fill="#1c2330" stroke="#60a5fa" stroke-width="1.2"/>
      <text x="38" y="21" text-anchor="middle" fill="#e6edf3" font-size="8.5" font-weight="700" font-family="sans-serif">MEMORY</text>
      <text x="38" y="30" text-anchor="middle" fill="#8b949e" font-size="8" font-family="monospace">${memCount} saved</text>
    </g>

    <!-- Mosh Brain Diamond/Node -->
    <g transform="translate(138, 12)">
      <rect width="116" height="40" rx="20" fill="url(#brainGrad)" stroke="#2dd4bf" stroke-width="1.6"/>
      <polygon points="22,12 30,20 22,28 14,20" fill="#2dd4bf"/>
      <text x="37" y="19" fill="#e6edf3" font-size="10" font-weight="800" font-family="sans-serif">MOSH BRAIN</text>
      <text x="37" y="30" fill="#8b949e" font-size="8" font-family="monospace">planner + LLM</text>
    </g>

    <!-- Local mosh-desk /agents Gateway Hub -->
    <g transform="translate(142, ${midY - 12})">
      <rect width="108" height="44" rx="10" fill="#1c2330" stroke="#2dd4bf" stroke-width="1.7"/>
      <text x="54" y="18" text-anchor="middle" fill="#2dd4bf" font-size="9.5" font-weight="800" font-family="sans-serif">MOSH-DESK</text>
      <text x="54" y="31" text-anchor="middle" fill="#e6edf3" font-size="8.5" font-family="monospace">POST /agents</text>
    </g>

    <!-- Sequential Local /agents Capsules -->
    ${agentShapes}

    <!-- Merge Junction Shape (Concentric Ring + Inner Diamond) -->
    <g transform="translate(544, ${midY + 10})">
      <circle r="16" fill="#161b22" stroke="${mergeColor}" stroke-width="2"/>
      <polygon points="0,-7 7,0 0,7 -7,0" fill="${mergeColor}"/>
      <text x="0" y="28" text-anchor="middle" fill="#8b949e" font-size="8" font-family="monospace">MERGE</text>
    </g>

    <line x1="560" y1="${midY + 10}" x2="588" y2="${midY + 10}" stroke="${outStroke}" stroke-width="2"/>

    <!-- Final Merged Deliverable Shape -->
    <g transform="translate(588, ${midY - 12})">
      <rect width="78" height="44" rx="9" fill="${isReady ? '#132a1e' : '#161b22'}" stroke="${outStroke}" stroke-width="1.6"/>
      <text x="39" y="19" text-anchor="middle" fill="${isReady ? '#4ade80' : '#e6edf3'}" font-size="9.5" font-weight="800" font-family="sans-serif">${isReady ? 'MERGED ✓' : 'OUTPUT'}</text>
      <text x="39" y="31" text-anchor="middle" fill="#8b949e" font-size="8" font-family="monospace">${artCount} file${artCount === 1 ? '' : 's'}</text>
    </g>
  </svg>`;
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
  STATE.chats = j.state.chats || [];
  STATE.localAgents = j.local_agents || [];
  if (!STATE.activeChatId && STATE.chats.length > 0) {
    STATE.activeChatId = STATE.chats[0].id;
  }
  updateSidebarFooter();
  renderChatList();
  renderActiveChat();
  if (STATE.activeTab === 'activity') renderActivityView();
  if (STATE.activeTab === 'usage') renderUsageView();
  if (STATE.activeTab === 'agents') renderLocalAgentsGrid();
}

function updateSidebarFooter() {
  $('foot-url').textContent = STATE.brain_url;
  $('foot-user').textContent = 'user: ' + (STATE.user || 'local');
  const installedCount = (STATE.localAgents || []).filter((a) => a.installed).length;
  $('nav-agents-badge').textContent = `${installedCount}/${(STATE.localAgents || []).length}`;
}

async function checkBrainHealth() {
  const pill = $('status-pill');
  const lbl = $('status-label');
  lbl.textContent = 'checking…';
  try {
    const r = await fetch('/api/desk/brain-health');
    const j = await r.json();
    STATE.brainOnline = !!j.ok;
    pill.className = 'pill ' + (j.ok ? 'online' : 'offline');
    lbl.textContent = j.ok ? 'mosh-brain connected' : 'mosh-brain offline';
  } catch {
    STATE.brainOnline = false;
    pill.className = 'pill offline';
    lbl.textContent = 'offline';
  }
}

// ---- Navigation -----------------------------------------------------------

function switchTab(tab) {
  STATE.activeTab = tab;
  document.querySelectorAll('[data-tab]').forEach((el) => {
    el.classList.toggle('active', el.dataset.tab === tab);
  });
  document.querySelectorAll('.view').forEach((v) => {
    v.classList.toggle('active', v.id === 'view-' + tab);
  });
  const titles = {
    chat: 'Chat · Mosh Desk',
    agents: 'Agents · Local /agents & Brain Workforce',
    tools: 'Tools',
    files: 'Files & Workspace Artifacts',
    activity: 'Activity',
    usage: 'Usage',
    settings: 'Settings',
  };
  $('topbar-title').textContent = titles[tab] || 'Mosh Desk';
  if (tab === 'agents') loadAgentsTab();
  if (tab === 'tools') loadToolsTab();
  if (tab === 'files') loadFilesTab();
  if (tab === 'activity') renderActivityView();
  if (tab === 'usage') renderUsageView();
  if (tab === 'settings') hydrateSettingsView();
}

// ---- Chats & Skill Uploads ------------------------------------------------

function toggleMobileChatList(open) {
  const list = $('chat-list');
  const ov = $('chat-overlay');
  const next = open !== undefined ? open : !list.classList.contains('open');
  list.classList.toggle('open', next);
  ov.classList.toggle('open', next);
}

async function createNewChat() {
  const r = await fetch('/api/desk/chats', { method: 'POST' });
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
  await fetch('/api/desk/chats/' + encodeURIComponent(id), { method: 'DELETE' });
  STATE.chats = STATE.chats.filter((c) => c.id !== id);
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
      <button class="chat-item ${c.id === STATE.activeChatId ? 'active' : ''}" onclick="selectChat('${esc(c.id)}')">
        <span class="chat-item-main">
          <span class="chat-item-title">${esc(c.title || 'New chat')}</span>
          <span class="chat-item-sub">${(c.messages || []).length} msg · local memory</span>
        </span>
        <span class="chat-item-del" title="Delete chat" onclick="deleteChatById(event, '${esc(c.id)}')">${ICONS['trash-2'] || '×'}</span>
      </button>`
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
            <span>${idx + 1}. ${esc(ag.name)}</span>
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
          <span class="stage-badge stage-${esc(run.stage)}">${esc(badgeText)}</span>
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

function renderActiveChat() {
  const chat = STATE.chats.find((c) => c.id === STATE.activeChatId);
  $('chat-header-title').textContent = chat ? chat.title || 'New chat' : 'Mosh Desk';
  $('chat-header-sub').textContent = chat ? `${(chat.messages || []).length} turns · local memory` : '';

  const box = $('messages');
  if (!chat || !(chat.messages || []).length) {
    box.innerHTML = `
      <div class="chat-welcome">
        <div class="logo" style="width:46px;height:46px;font-size:24px">${ICONS['brain'] || ''}</div>
        <h3>Mosh Desk — Local Agent &amp; Skill Workspace</h3>
        <p>
          Attach <b>Skill files</b> with <b>+ Skill</b> or ask Mosh Brain to build something.
          Mosh Brain selects the needed agents, checks your local <code>/agents</code> folder, asks permission before downloading missing agents from GitHub, and runs them one by one through <code>POST /agents</code> with your local memory.
        </p>
        <div class="quick-prompts">
          <button class="quick-chip" onclick="useQuickPrompt('Build a small JavaScript HTML shop with product cards and a live cart')">Build a small JS + HTML shop</button>
          <button class="quick-chip" onclick="useQuickPrompt('Create a responsive task dashboard in HTML/JS and audit its security')">Build dashboard + security audit</button>
          <button class="quick-chip" onclick="useQuickPrompt('How does Mosh Desk coordinate local /agents with Mosh Brain?')">Ask Mosh Brain a question</button>
        </div>
      </div>`;
    return;
  }

  box.innerHTML = chat.messages
    .map((m) => {
      const skillBadges = (m.skills || [])
        .map((s) => `<span class="skill-chip">${ICONS['file-text'] || ''} ${esc(s.name)}</span>`)
        .join('');
      if (m.run) {
        return `
          <div class="msg assistant">
            <div class="msg-meta">
              <span class="role-pill">MOSH-DESK · ORCHESTRATOR</span>
              <span>${fmtTime(m.ts)}</span>
            </div>
            ${renderOrchestrationCard({ chatId: chat.id, id: m.id }, m.run)}
          </div>`;
      }
      const isUser = m.role === 'user';
      const copyBtn =
        !isUser && m.text
          ? `<button class="msg-copy-btn" onclick="copyRawText('${ encodeURIComponent(m.text) }')">${ICONS['copy'] || ''} Copy</button>`
          : '';
      const bodyHtml =
        m.status === 'streaming' && !m.text
          ? '<div class="bubble typing"><span></span><span></span><span></span></div>'
          : isUser
            ? `<div class="bubble">${esc(m.text)}</div>`
            : `<div class="bubble">${renderMarkdown(m.text)}</div>`;
      return `
        <div class="msg ${isUser ? 'user' : 'assistant'}" id="msg-${m.id}">
          <div class="msg-meta">
            <span class="role-pill">${esc(m.author || (isUser ? 'YOU' : 'MOSH BRAIN'))}</span>
            <span>${fmtTime(m.ts)}</span>
            ${copyBtn}
          </div>
          ${skillBadges ? `<div class="skill-chips">${skillBadges}</div>` : ''}
          ${bodyHtml}
        </div>`;
    })
    .join('');

  requestAnimationFrame(() => {
    box.scrollTop = box.scrollHeight;
  });
}

window.useQuickPrompt = function(text) {
  $('chat-input').value = text;
  $('chat-input').focus();
};

async function sendMessage() {
  const input = $('chat-input');
  const text = input.value.trim();
  if (!text || STATE.busy) return;

  if (!STATE.activeChatId) {
    await createNewChat();
  }
  const chatId = STATE.activeChatId;
  const skillIds = STATE.pendingSkills.map((s) => s.id);

  STATE.busy = true;
  $('send-btn').disabled = true;
  input.value = '';
  STATE.pendingSkills = [];
  renderPendingSkills();

  try {
    const resp = await fetch(`/api/desk/chats/${encodeURIComponent(chatId)}/send`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ message: text, skill_ids: skillIds }),
    });
    const data = await resp.json();
    if (data.chat) {
      const idx = STATE.chats.findIndex((c) => c.id === chatId);
      if (idx >= 0) STATE.chats[idx] = data.chat;
      else STATE.chats.unshift(data.chat);
      renderChatList();
      renderActiveChat();
    }

    if (data.mode === 'chat' && data.assistant_msg_id) {
      await streamDirectBrainChat(chatId, data.assistant_msg_id, text, skillIds);
    }
  } catch (e) {
    alert('Failed sending message: ' + e.message);
  } finally {
    STATE.busy = false;
    $('send-btn').disabled = false;
    fetchDeskState();
  }
}

async function streamDirectBrainChat(chatId, assistantMsgId, message, skillIds) {
  const resp = await fetch(`/api/desk/chats/${encodeURIComponent(chatId)}/stream`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ assistant_msg_id: assistantMsgId, message, skill_ids: skillIds }),
  });
  if (!resp.ok || !resp.body) throw new Error('Chat HTTP ' + resp.status);

  const reader = resp.body.getReader();
  const dec = new TextDecoder();
  let buf = '';
  const chat = STATE.chats.find((c) => c.id === chatId);
  const msg = chat?.messages.find((m) => m.id === assistantMsgId);

  try {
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
        if (ev.type === 'word' && msg) {
          msg.text = (msg.text || '') + (ev.word || '');
          renderActiveChat();
        } else if (ev.type === 'done' && msg) {
          msg.status = 'done';
          renderActiveChat();
        } else if (ev.type === 'error' && msg) {
          msg.text = (msg.text || '') + '\n\n⚠ ' + (ev.error || 'Chat error');
          msg.status = 'error';
          renderActiveChat();
        }
      }
    }
    if (msg && msg.status === 'streaming') throw new Error('Connection closed before completion. Ask Mosh to continue.');
  } catch (e) {
    if (msg) {
      msg.text = (msg.text || '') + '\n\n⚠ ' + e.message;
      msg.status = 'error';
      renderActiveChat();
    }
  } finally {
    reader.releaseLock();
  }

}

window.approveRun = async function(chatId, runId) {
  if (STATE.busy) return;
  STATE.busy = true;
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
          const chat = STATE.chats.find((c) => c.id === chatId);
          const m = chat?.messages.find((x) => x.run && x.run.id === runId);
          if (m) {
            m.run = ev.run;
            renderActiveChat();
          }
        }
      }
    }
  } catch (e) {
    alert('Execution error: ' + e.message);
  } finally {
    STATE.busy = false;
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
            a.installed
              ? `<button class="btn sm danger" onclick="uninstallLocalAgent('${esc(a.manifest.id)}')">Remove from /agents</button>`
              : `<button class="btn sm" onclick="installLocalAgent('${esc(a.manifest.id)}')">Download from GitHub</button>`
          }
        </div>
      </div>`
    )
    .join('');
}

window.installLocalAgent = async function(id) {
  await fetch(`/api/desk/local-agents/${encodeURIComponent(id)}/install`, { method: 'POST' });
  await fetchDeskState();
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
const TOOL_SAMPLES = {
  text_stats: '{"text":"Mosh Desk connects local /agents to Mosh Brain."}',
  json_tool: '{"json":"{\\"desk\\":true,\\"agents\\":[\\"coder\\",\\"ui_builder\\"]}","mode":"pretty"}',
  markdown_strip: '{"markdown":"# Mosh Desk\\n\\n**Rust** local agent orchestrator."}',
  slugify: '{"text":"Mosh Desk — Local Agent OS!","sep":"-"}',
  case_convert: '{"text":"hello mosh desk","to":"snake"}',
  base64_codec: '{"data":"Mosh Desk","mode":"encode"}',
};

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
  $('tool-args').value = TOOL_SAMPLES[id] || '{}';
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

async function loadFilesTab(autoOpenKey) {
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

// ---- Boot -----------------------------------------------------------------

document.querySelectorAll('[data-tab]').forEach((btn) => {
  btn.addEventListener('click', () => switchTab(btn.dataset.tab));
});
$('new-chat-btn').addEventListener('click', createNewChat);
$('header-new-chat-btn').addEventListener('click', createNewChat);
$('mobile-list-btn').addEventListener('click', () => toggleMobileChatList());
$('chat-overlay').addEventListener('click', () => toggleMobileChatList(false));
$('check-btn').addEventListener('click', checkBrainHealth);
$('send-btn').addEventListener('click', sendMessage);
$('chat-input').addEventListener('keydown', (e) => {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault();
    sendMessage();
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

// Drag & drop skill files directly onto the composer
const compWrap = $('composer-wrap');
compWrap.addEventListener('dragover', (e) => { e.preventDefault(); compWrap.style.borderColor = 'var(--accent)'; });
compWrap.addEventListener('dragleave', () => { compWrap.style.borderColor = ''; });
compWrap.addEventListener('drop', (e) => {
  e.preventDefault();
  compWrap.style.borderColor = '';
  if (e.dataTransfer?.files?.length) handleSkillFileInput(e.dataTransfer.files);
});

fetchDeskState();
checkBrainHealth();
setInterval(checkBrainHealth, 30000);
"##;

const HTML_TEMPLATE: &str = r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>MOSH-DESK — Local Agent &amp; Skill Console</title>
  <style>__STYLE__</style>
</head>
<body>
<div class="app">
  <aside class="sidebar">
    <div class="brand">
      <div class="logo">__IC_BRAIN__</div>
      <div>
        <h1>MOSH</h1>
        <small>MOSH-DESK</small>
      </div>
    </div>
    <div class="tagline">
      Local Rust workspace connected to <b>Mosh Brain</b>. Upload skills, approve GitHub <code>/agents</code> installs, and watch every agent merge live via <code>POST /agents</code>.
    </div>

    <nav class="nav">
      <button type="button" class="nav-item active" data-tab="chat">__IC_CHAT__<span>Chat</span></button>
      <button type="button" class="nav-item" data-tab="agents">__IC_USERS__<span>Agents</span><span class="nav-badge" id="nav-agents-badge">0/13</span></button>
      <button type="button" class="nav-item" data-tab="tools">__IC_WRENCH__<span>Tools</span></button>
      <button type="button" class="nav-item" data-tab="files">__IC_FILE__<span>Files</span></button>
      <button type="button" class="nav-item" data-tab="activity">__IC_ACTIVITY__<span>Activity</span></button>
      <button type="button" class="nav-item" data-tab="usage">__IC_CHART__<span>Usage</span></button>
      <button type="button" class="nav-item" data-tab="settings">__IC_SETTINGS__<span>Settings</span></button>
    </nav>

    <div class="foot">
      <span id="foot-url">https://mosh-workforce.onrender.com</span><br/>
      gateway: <code>/agents</code> · <span id="foot-user">user: local</span>
    </div>
  </aside>

  <main class="main">
    <div class="topbar">
      <h2 id="topbar-title">Chat · Mosh Desk</h2>
      <div class="spacer"></div>
      <span class="pill" id="status-pill"><span class="dot"></span><span id="status-label">checking…</span></span>
      <button class="btn sm ghost" id="check-btn">__IC_REFRESH__ Check</button>
    </div>

    <!-- CHAT VIEW -->
    <section class="view chat-view active" id="view-chat">
      <aside class="chat-list" id="chat-list">
        <div class="chat-list-head">
          <div class="chat-list-title">Chats</div>
          <button class="btn sm" id="new-chat-btn">__IC_PLUS__ New</button>
        </div>
        <div class="chat-list-items" id="chat-list-items"></div>
      </aside>
      <div class="chat-overlay" id="chat-overlay"></div>

      <div class="chat-main">
        <header class="chat-header">
          <button class="icon-btn chat-menu-btn" id="mobile-list-btn" aria-label="Toggle chats">
            <span class="hamburger"></span><span class="hamburger"></span><span class="hamburger"></span>
          </button>
          <div class="chat-header-title" id="chat-header-title">Mosh Desk</div>
          <div class="chat-header-meta"><span id="chat-header-sub"></span></div>
          <button class="icon-btn" id="header-new-chat-btn" title="New chat">__IC_PLUS__</button>
        </header>

        <div class="messages" id="messages"></div>

        <div class="composer-wrap" id="composer-wrap">
          <div class="skill-chips" id="pending-skills" style="display:none"></div>
          <div class="composer">
            <input type="file" id="skill-file-input" multiple accept=".md,.txt,.json,.js,.ts,.html,.css,.rs,.py,.toml,.yaml,.yml,.csv" style="display:none" />
            <textarea id="chat-input" placeholder="Ask Mosh Brain, or e.g. 'Build a small JavaScript HTML shop' (+ attach Skill files)…"></textarea>
            <div class="composer-actions">
              <button type="button" class="btn ghost" id="skill-btn" title="Upload Skill file(s) with this message">__IC_UPLOAD__ + Skill</button>
              <button type="button" class="btn" id="send-btn">__IC_SEND__ Send</button>
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- AGENTS VIEW -->
    <section class="view" id="view-agents" style="overflow-y:auto">
      <div class="card" style="margin-bottom:14px">
        <h3>Local <code>/agents</code> Directory · Single Outbound Gateway <code>POST /agents</code></h3>
        <p style="font-size:12px;color:var(--muted);margin-bottom:12px">
          Agents installed locally in <code>/agents/&lt;id&gt;/manifest.json</code>. Missing agents are downloaded from GitHub (<code>Nour-yahyaoui/mosh-workforce</code>) after you approve permission. Every agent communicates exclusively with local <code>mosh-desk</code> <code>/agents</code>.
        </p>
        <div class="grid" id="local-agents-grid"></div>
      </div>

      <div class="split" style="overflow:visible">
        <div class="col" style="overflow:visible">
          <div class="card">
            <h3>Mosh Brain Remote Status</h3>
            <div class="status-grid">
              <div class="stat"><div class="k">Support (WhatsApp)</div><div class="v" id="ag-sup-status">—</div></div>
              <div class="stat"><div class="k">Research (Brain)</div><div class="v" id="ag-res-status">—</div></div>
              <div class="stat"><div class="k">Research Queries</div><div class="v" id="ag-res-queries">—</div></div>
            </div>
          </div>
        </div>
        <div class="col" style="overflow:visible">
          <div class="card">
            <h3>Direct Brain Research Test</h3>
            <input id="res-topic" placeholder="Research topic…" style="margin-bottom:8px" />
            <div class="row" style="margin-bottom:8px">
              <input id="res-focus" placeholder="Focus (optional)" />
              <select id="res-depth" style="width:auto">
                <option value="brief">Brief</option>
                <option value="standard" selected>Standard</option>
                <option value="deep">Deep</option>
              </select>
            </div>
            <button class="btn" onclick="runResearchTest()">Run Research</button>
            <div class="reply empty" id="res-reply" style="margin-top:10px;min-height:80px">Report appears here.</div>
          </div>
        </div>
      </div>
    </section>

    <!-- TOOLS VIEW -->
    <section class="view" id="view-tools">
      <div class="split">
        <div class="col">
          <h3 style="font-size:11px;letter-spacing:1.5px;color:var(--muted);text-transform:uppercase;margin-bottom:10px">Mosh Brain Tools</h3>
          <div class="list" id="tools-list"></div>
        </div>
        <div class="col">
          <div class="card" style="flex:1;display:flex;flex-direction:column;min-height:0">
            <b id="tool-sel-name" style="font-size:14px;margin-bottom:4px">Select a tool</b>
            <p id="tool-sel-desc" style="font-size:12px;color:var(--muted);margin-bottom:10px">Pick a tool on the left to inspect and invoke it.</p>
            <textarea id="tool-args" style="font-family:var(--mono);font-size:12px;min-height:100px" placeholder="{}"></textarea>
            <div class="row" style="margin-top:10px">
              <button class="btn" onclick="invokeSelectedTool()">Run tool</button>
            </div>
            <div class="reply empty" id="tool-out" style="margin-top:10px;font-family:var(--mono);font-size:12px">Tool output appears here.</div>
          </div>
        </div>
      </div>
    </section>

    <!-- FILES VIEW -->
    <section class="view" id="view-files">
      <div class="split">
        <div class="col">
          <h3 style="font-size:11px;letter-spacing:1.5px;color:var(--muted);text-transform:uppercase;margin-bottom:10px">Workspace Artifacts, Uploaded Skills &amp; Brain Files</h3>
          <div class="list" id="files-list"></div>
        </div>
        <div class="col">
          <div class="card" style="flex:1;display:flex;flex-direction:column;min-height:0">
            <b id="file-title" style="font-size:14px;margin-bottom:10px">Select a file</b>
            <div class="reply empty" id="file-content" style="font-family:var(--mono);font-size:12.5px">Open a generated shop file, uploaded skill, or server file.</div>
          </div>
        </div>
      </div>
    </section>

    <!-- ACTIVITY VIEW -->
    <section class="view" id="view-activity">
      <div class="card" style="margin-bottom:14px">
        <h3>Activity Log</h3>
        <div class="row">
          <input id="act-filter" placeholder="Filter by action, target or summary…" />
          <button class="btn danger" id="act-clear-btn">Clear log</button>
        </div>
      </div>
      <div class="table-wrap">
        <table class="act">
          <thead><tr><th>Time</th><th>User</th><th>Action</th><th>Target</th><th>Summary</th></tr></thead>
          <tbody id="act-tbody"></tbody>
        </table>
      </div>
    </section>

    <!-- USAGE VIEW -->
    <section class="view" id="view-usage" style="overflow-y:auto">
      <div class="card">
        <div class="row" style="margin-bottom:12px">
          <h3 style="margin:0">Mosh Desk Usage</h3>
          <button class="btn sm danger" id="usage-reset-btn" style="margin-left:auto">Reset usage</button>
        </div>
        <div class="status-grid" id="usage-stats"></div>
      </div>
    </section>

    <!-- SETTINGS VIEW -->
    <section class="view" id="view-settings" style="overflow-y:auto">
      <div class="card" style="max-width:620px">
        <h3>Mosh Brain Connection</h3>
        <div class="field">
          <label>Mosh Brain Server URL</label>
          <input id="set-brain-url" placeholder="https://mosh-workforce.onrender.com" />
          <span class="hint">Mosh Desk connects here for planning, streaming chat, and forwarding local <code>/agents</code> gateway requests.</span>
        </div>
        <div class="field">
          <label>Display User</label>
          <input id="set-user" placeholder="local" />
        </div>
        <div class="field">
          <label>Auth Token (Optional)</label>
          <input id="set-token" type="password" placeholder="(not set)" />
        </div>
        <div class="row">
          <button class="btn" onclick="saveDeskSettings()">Save &amp; Verify</button>
          <span id="set-saved-msg" style="font-size:12px;color:var(--success)"></span>
        </div>
      </div>
    </section>
  </main>

  <nav class="bottom-nav">
    <button type="button" class="bottom-nav-item active" data-tab="chat">__IC_CHAT__<span>Chat</span></button>
    <button type="button" class="bottom-nav-item" data-tab="agents">__IC_USERS__<span>Agents</span></button>
    <button type="button" class="bottom-nav-item" data-tab="tools">__IC_WRENCH__<span>Tools</span></button>
    <button type="button" class="bottom-nav-item" data-tab="files">__IC_FILE__<span>Files</span></button>
    <button type="button" class="bottom-nav-item" data-tab="activity">__IC_ACTIVITY__<span>Activity</span></button>
  </nav>
</div>

<script>
const ICONS = __ICONS_JSON__;
__SCRIPT__
</script>
</body>
</html>
"##;

pub fn index() -> String {
    HTML_TEMPLATE
        .replace("__STYLE__", STYLE)
        .replace("__SCRIPT__", SCRIPT)
        .replace("__ICONS_JSON__", &build_icons_json())
        .replace("__IC_BRAIN__", &ic("brain"))
        .replace("__IC_CHAT__", &ic("message-circle"))
        .replace("__IC_USERS__", &ic("users"))
        .replace("__IC_WRENCH__", &ic("wrench"))
        .replace("__IC_FILE__", &ic("file-text"))
        .replace("__IC_ACTIVITY__", &ic("activity"))
        .replace("__IC_CHART__", &ic("chart-bar"))
        .replace("__IC_SETTINGS__", &ic_or("settings", "key"))
        .replace("__IC_REFRESH__", &ic("refresh-cw"))
        .replace("__IC_PLUS__", &ic("plus"))
        .replace("__IC_UPLOAD__", &ic_or("upload", "plus"))
        .replace("__IC_SEND__", &ic("send"))
}
