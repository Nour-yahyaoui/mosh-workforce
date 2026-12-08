//! Embedded `mosh-desk` UI served directly from Rust.
//!
//! A monochrome, command-first workspace with shared light/dark design tokens.
//! Served by Rust, with skill uploads, permission-gated local agents, persistent
//! chats, accessible navigation, and no TypeScript or frontend build step.

const MARK: &str = r#"<svg viewBox="0 0 100 82" fill="currentColor" aria-hidden="true"><path d="M4 3Q4 0 7 2L50 36 93 2Q96 0 96 3V78Q96 80 94 80H80Q78 80 78 78V33L50 55 22 33V68L7 80Q4 82 4 78Z"/></svg>"#;

const ICONS_LIST: &[&str] = &[
    "home", "cube", "folder", "arrow-up", "panel-left", "x",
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
    let paths = match name {
        "chart-bar" => Some(r#"<rect x="3" y="13" width="4" height="8" rx="1"/><rect x="10" y="8" width="4" height="13" rx="1"/><rect x="17" y="3" width="4" height="18" rx="1"/>"#),
        "home" => Some(r#"<path d="m3 10 9-7 9 7v10a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1Z"/>"#),
        "cube" => Some(r#"<path d="m12 3 9 5v9l-9 5-9-5V8Zm0 10L3 8m9 5 9-5m-9 5v9M3 8l9-5 9 5"/>"#),
        "folder" => Some(r#"<path d="M3 7V5a2 2 0 0 1 2-2h5l2 4h7a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/>"#),
        "arrow-up" => Some(r#"<path d="M12 20V4m-7 7 7-7 7 7"/>"#),
        "panel-left" => Some(r#"<rect x="3" y="3" width="18" height="18" rx="3"/><path d="M9 3v18"/>"#),
        "x" => Some(r#"<path d="m6 6 12 12M6 18 18 6"/>"#),
        "sparkles" => Some(r#"<path d="m12 2 2.6 7.4L22 12l-7.4 2.6L12 22l-2.6-7.4L2 12l7.4-2.6Z"/>"#),
        _ => None,
    };
    if let Some(paths) = paths {
        return format!(r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{paths}</svg>"#);
    }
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
  color-scheme: dark;
  --bg: #050505; --bg-2: #080808; --surface: #0c0c0c; --surface-2: #171717; --surface-3: #202020;
  --border: #222222; --border-light: #3f3f46; --text: #ffffff; --muted: #a1a1aa; --faint: #85858e;
  --accent: #ffffff; --accent-hover: #dedede; --accent-dim: #3f3f46; --on-accent: #000000;
  --blue: var(--text); --purple: var(--muted); --danger: var(--text); --danger-bg: var(--surface-2);
  --success: var(--text); --success-bg: var(--border-light); --warn: var(--muted);
  --rail-width: 88px;
  --radius: 14px; --radius-sm: 9px; --radius-lg: 20px;
  --mono: ui-monospace, "SF Mono", Menlo, Consolas, monospace;
  --sans: Inter, Geist, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  --shadow: 0 16px 50px #00000020; --ambient: #ffffff02;
}
:root[data-theme="light"] {
  color-scheme: light;
  --bg: #ffffff; --bg-2: #fcfcfc; --surface: #ffffff; --surface-2: #f4f4f5; --surface-3: #eaeaea;
  --border: #e5e5e7; --border-light: #c6c6cb; --text: #050505; --muted: #52525b; --faint: #71717a;
  --accent: #050505; --accent-hover: #292929; --accent-dim: #d4d4d8; --on-accent: #ffffff;
  --shadow: 0 14px 38px #00000007; --ambient: #00000002;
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
  background: var(--accent); color: var(--on-accent); font-size: 19px; flex-shrink: 0;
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
  background: var(--accent); color: var(--on-accent);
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
.tag.accent { color: var(--accent); border-color: var(--accent-dim); background: var(--surface-2); }
.tag.ok { color: var(--success); border-color: var(--success-bg); background: var(--surface-2); }
.tag.warn { color: var(--warn); border-color: var(--border-light); }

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
  background: var(--surface-2);
  color: var(--text); font-weight: 500; border-bottom-right-radius: 4px;
}
.msg.assistant .bubble {
  background: var(--surface); border: 1px solid var(--border); border-bottom-left-radius: 4px; width: 100%;
}

.skill-chips { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 4px; }
.skill-chip {
  display: inline-flex; align-items: center; gap: 6px;
  padding: 4px 10px; border-radius: 999px; font-size: 11px; font-family: var(--mono);
  background: var(--surface-2); color: var(--accent); border: 1px solid var(--accent-dim);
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
.progress-bar { height: 100%; background: var(--text); transition: width .35s ease; }

.svg-topology-wrap {
  padding: 12px 14px; background: var(--bg-2); border-bottom: 1px solid var(--border);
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
.orch-agent-box.running { border-color: var(--blue); background: var(--surface-2); }
.orch-agent-box.done { border-color: var(--border-light); }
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
  background: var(--surface-2); border: 1px solid var(--border-light);
  font-size: 12.5px; line-height: 1.55; color: var(--text);
}
.perm-banner.ready-local {
  background: var(--surface-2); border-color: var(--accent-dim);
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
  margin: 0 0 10px; padding: 11px 13px; background: var(--bg-2);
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
/* mosh-desk — a single layout, two token-driven themes. */
[hidden] { display: none !important; }
button, input, textarea, select { font: inherit; }
button { color: inherit; }
button, a, input, textarea, select, summary { -webkit-tap-highlight-color: transparent; }
button { touch-action: manipulation; }
button:focus-visible, a:focus-visible, summary:focus-visible { outline: 2px solid var(--text); outline-offset: 5px; }
input:focus-visible, select:focus-visible, textarea:focus-visible { outline: 2px solid var(--text); outline-offset: 2px; }
.sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; border: 0; }
.skip-link { position: fixed; top: -80px; left: 110px; z-index: 200; background: var(--text); color: var(--bg); padding: 12px 20px; border-radius: 8px; }
.skip-link:focus { top: 16px; }
body { font-size: 14px; }
.app { grid-template-columns: var(--rail-width) minmax(0, 1fr); height: 100dvh; }
.sidebar { padding: 28px 16px 24px; overflow: visible; z-index: 60; align-items: center; }
.brand { display: grid; place-items: center; width: 48px; height: 44px; padding: 0; background: none; color: var(--text); border: 0; cursor: pointer; margin: 0; }
.brand svg { width: 34px; height: 29px; }
.rail-separator { width: 40px; height: 1px; background: var(--border); margin: 46px 0 24px; }
.nav { gap: 8px; margin: 0; width: 100%; align-items: center; }
.nav-item { position: relative; width: 48px; height: 48px; padding: 0; justify-content: center; border-radius: 14px; color: var(--muted); }
.nav-item.active { color: var(--text); background: var(--surface-3); }
.nav-icon { display: grid; place-items: center; }
.nav-item svg { width: 20px; height: 20px; }
.nav-tooltip { position: absolute; left: calc(100% + 18px); font-size: 12px; font-weight: 500; background: var(--text); color: var(--bg); border-radius: 7px; padding: 7px 11px; pointer-events: none; opacity: 0; transform: translateX(-3px); transition: .15s; white-space: nowrap; }
.nav-item:hover .nav-tooltip, .nav-item:focus-visible .nav-tooltip { opacity: 1; transform: none; }
.rail-account { margin-top: auto; display: flex; align-items: center; flex-direction: column; }
.rail-account .rail-separator { margin: 22px 0; }
.avatar { width: 40px; height: 40px; border-radius: 50%; border: 1px solid var(--border); background: var(--surface-3); color: var(--text); font-size: 18px; cursor: pointer; }
.main { position: relative; background: var(--bg); }
.topbar { min-height: 80px; padding: 18px 28px; border: 0; background: transparent; gap: 12px; position: relative; z-index: 10; }
.pill { font-family: inherit; font-size: 12px; gap: 10px; padding: 11px 17px; background: transparent; cursor: pointer; color: var(--text); min-height: 44px; }
.pill:hover { background: var(--surface-2); }
.pill .dot { height: 9px; width: 9px; }
.pill.online .dot { background: #28bd73; }
.pill.offline .dot { background: var(--muted); }
.status-chevron { color: var(--muted); font-size: 16px; line-height: 1; }
.icon-btn { width: 44px; height: 44px; border: 0; background: transparent; border-radius: 50%; }
.icon-btn svg { width: 19px; height: 19px; }
.settings-trigger svg { width: 20px; height: 20px; }
.history-trigger { color: var(--faint); }
.view { padding: 10px clamp(24px, 4vw, 72px) 40px; gap: 0; }
.view.chat-view { position: static; }
.chat-main { width: 100%; max-width: 1150px; margin: 0 auto; }
.chat-main.is-home { justify-content: center; max-width: 1000px; padding: 0 32px 48px; }
.home-welcome { text-align: center; flex-shrink: 0; margin: 0 auto 28px; }
.hero-mark { width: 92px; height: 76px; margin: 0 auto 24px; color: var(--text); }
.hero-mark svg { height: 100%; width: 100%; }
.home-welcome h1 { font-size: clamp(32px, 3.3vw, 44px); font-weight: 650; letter-spacing: -1.5px; line-height: 1.2; margin-bottom: 10px; }
.home-welcome p { font-size: clamp(16px, 1.6vw, 20px); font-weight: 400; color: var(--muted); letter-spacing: -.45px; line-height: 1.5; }
.chat-main:not(.is-home) .home-welcome { display: none; }
.chat-main.is-home .messages, .chat-main.is-home .chat-header { display: none; }
.composer-wrap { border: 0; background: transparent; padding: 10px 28px 22px; gap: 9px; }
.is-home .composer-wrap { width: 100%; max-width: 820px; padding: 0; margin: 0 auto; }
.composer { border: 1px solid var(--border-light); border-radius: 32px; padding: 10px; gap: 12px; align-items: center; min-height: 68px; background: var(--surface); transition: border-color .18s, box-shadow .18s; box-shadow: var(--shadow); }
.is-home .composer { border-color: var(--border); border-radius: 36px; padding: 9px 11px; min-height: 68px; gap: 8px; }
.composer:focus-within { border-color: var(--text); box-shadow: 0 0 0 3px var(--surface-3); }
.composer textarea { border: 0; background: transparent; outline: 0; box-shadow: none; padding: 9px 4px; min-height: 42px; height: 42px; max-height: 150px; resize: none; font-size: 16px; line-height: 24px; }
.is-home .composer textarea { font-size: 16px; min-width: 0; }
.composer textarea:focus-visible { outline: 0; }
.composer-attach { display: grid; place-items: center; width: 44px; min-width: 44px; height: 44px; border-radius: 50%; background: transparent; color: var(--text); border: 0; cursor: pointer; }
.composer-attach:hover { background: var(--surface-2); }
.composer-attach svg { width: 20px; height: 20px; }
.wall-glyph { display: block; width: 18px; height: 18px; }
.submit-command { display: grid; place-items: center; width: 48px; min-width: 48px; height: 48px; border: 0; border-radius: 50%; background: var(--text); color: var(--bg); cursor: pointer; transition: opacity .15s, transform .15s; }
.is-home .submit-command { width: 46px; min-width: 46px; height: 46px; }
.submit-command svg { width: 21px; height: 21px; }
.submit-command:hover { opacity: .8; transform: translateY(-1px); }
.submit-command:disabled { opacity: .35; cursor: wait; transform: none; }
.composer-hint { display: flex; justify-content: space-between; gap: 10px; font-size: 10px; color: var(--faint); padding: 1px 16px 0; }
.is-home .composer-hint { visibility: hidden; height: 0; padding: 0; }
.is-home .composer-wrap:focus-within .composer-hint { visibility: visible; }
.quick-actions { display: flex; gap: 10px; justify-content: center; flex-wrap: wrap; margin: 22px auto 0; max-width: 820px; }
.chat-main:not(.is-home) .quick-actions { display: none; }
.quick-action { display: inline-flex; align-items: center; justify-content: center; gap: 9px; border-radius: 28px; padding: 11px 18px; border: 1px solid var(--border); background: transparent; color: var(--text); font-size: 13px; cursor: pointer; min-height: 44px; transition: background .15s, border-color .15s; }
.quick-action svg { width: 18px; height: 18px; }
.quick-action:hover { background: var(--surface-2); border-color: var(--border-light); }
.chat-header { margin: 0 28px; padding: 0 0 16px; border: 0; min-height: 44px; }
.chat-header-title { font-size: 15px; font-weight: 500; }
.chat-header-meta { font-size: 10px; }
.messages { padding: 24px 28px; gap: 28px; scroll-behavior: smooth; }
.msg { animation: none; max-width: 85%; }
.msg.assistant { max-width: 100%; }
.msg-meta { text-transform: none; letter-spacing: 0; font-size: 11px; font-weight: 500; }
.msg-meta .role-pill { border: 0; background: transparent; padding-left: 0; color: var(--text); }
.msg .bubble { font-size: 15px; line-height: 1.8; border-radius: 18px; padding: 14px 19px; }
.msg.user .bubble { border-radius: 22px 22px 5px 22px; color: var(--text); background: var(--surface-2); white-space: pre-wrap; }
.msg.assistant .bubble { background: transparent; border: 0; padding: 4px 0; }
.md { font-size: 15px; line-height: 1.8; }
.md h1 { font-size: 24px; }.md h2 { font-size: 20px; }.md h3 { font-size: 17px; }
.md pre { padding: 18px; border-radius: 13px; }
.skill-chip, .tag.accent, .tag.ok, .tag.warn { color: var(--text); background: var(--surface-2); border-color: var(--border); }
.chat-list { position: absolute; left: 0; top: 0; bottom: 0; z-index: 45; width: min(340px, 85vw); background: var(--bg-2); transform: translateX(-105%); visibility: hidden; transition: transform .2s, visibility .2s; box-shadow: var(--shadow); }
.chat-list.open { transform: translateX(0); visibility: visible; }
.chat-overlay.open { display: block; position: absolute; inset: 0; background: #00000050; z-index: 40; }
.chat-list-head { gap: 8px; padding: 25px 18px; }.chat-list-title { flex: 1; }
.chat-item { min-height: 54px; }.chat-item-del { width: 32px; height: 32px; }
.chat-list-items { padding: 10px; }
.chat-history-row { display: flex; gap: 3px; align-items: center; }.chat-history-row .chat-item { flex: 1; min-width: 0; }.chat-history-row .chat-item-del { border: 0; background: transparent; flex-shrink: 0; }
body, .main, .sidebar, .composer, .card, .nav-item, .pill { transition: background-color .18s, color .18s, border-color .18s; }
.page-heading { margin: 15px 0 34px; flex-shrink: 0; }
.page-heading h1 { font-size: 32px; font-weight: 600; letter-spacing: -1px; margin-bottom: 9px; }
.page-heading p, .settings-description { color: var(--muted); font-size: 14px; line-height: 1.6; }
.card { padding: 24px; border-radius: 18px; box-shadow: none; background: var(--surface); }
.card h3 { text-transform: none; letter-spacing: 0; font-size: 14px; font-weight: 600; color: var(--text); margin-bottom: 18px; }
button.btn { border-radius: 30px; padding: 11px 18px; font-weight: 500; font-size: 12px; min-height: 40px; }
button.btn.sm { border-radius: 20px; min-height: 34px; }
button.btn.ghost { background: transparent; color: var(--text); }
button.btn.danger { border-color: var(--border); }
.row { flex-wrap: wrap; }.field { margin-bottom: 22px; gap: 9px; }
.field label, dialog label { font-size: 12px; letter-spacing: 0; text-transform: none; color: var(--text); }
.field .hint, .hint { font-size: 11px; line-height: 1.7; color: var(--muted); }
input, select, textarea { padding: 12px 14px; font-size: 13px; }
.settings-layout { max-width: 800px; display: flex; flex-direction: column; gap: 24px; padding-bottom: 30px; }
.settings-layout > .card { max-width: none !important; }
.settings-description { margin: -7px 0 24px; }
.theme-options { display: flex; gap: 15px; margin-bottom: 18px; }
.theme-option { flex: 1; border: 1px solid var(--border); border-radius: 12px; padding: 10px; background: transparent; color: var(--muted); font-size: 12px; cursor: pointer; text-align: left; }
.theme-option[aria-pressed="true"] { border-color: var(--text); color: var(--text); }
.theme-swatch { position: relative; display: block; height: 80px; border: 1px solid #b0b0b045; border-radius: 7px; margin-bottom: 12px; overflow: hidden; }
.light-swatch { background: #fff; color: #050505; }.dark-swatch { background: #050505; color: #fff; }.system-swatch { background: linear-gradient(90deg,#fff 50%,#050505 50%); color: #888; }
.theme-swatch:before { content: ''; position: absolute; inset: 0 auto 0 0; width: 18%; border-right: 1px solid #8884; background: #8881; }
.theme-swatch i { position: absolute; width: 18px; height: 12px; border: 3px solid currentColor; border-top: 0; left: calc(59% - 9px); top: 18px; }
.theme-swatch b { position: absolute; height: 10px; border: 1px solid #8886; width: 52%; left: 33%; top: 48px; border-radius: 20px; }
.workspace-links .row { margin-bottom: 18px; }.workspace-links p { margin-bottom: 3px; }
.advanced-panel { border-top: 1px solid var(--border); margin-top: 16px; padding: 22px 0; }
.advanced-panel > summary { cursor: pointer; color: var(--muted); margin-bottom: 22px; font-size: 13px; }
.grid { grid-template-columns: repeat(auto-fill,minmax(250px,1fr)); gap: 16px; }
.wf-card { padding: 22px; border-radius: 15px; background: var(--bg); cursor: default; }.wf-card:hover { background: var(--bg); border-color: var(--border-light); }
.wf-name { font-size: 15px; }.wf-role { font-size: 10px; color: var(--muted); margin-top: 8px; }.wf-desc { line-height: 1.7; margin-top: 12px; font-size: 12px; }
.section-tabs { display: flex; gap: 6px; margin-top: 24px; }.section-tabs button { padding: 9px 17px; background: transparent; border: 1px solid var(--border); border-radius: 30px; cursor: pointer; }.section-tabs button.active { color: var(--bg); background: var(--text); }
.text-link { background: none; border: 0; color: var(--text); padding: 12px 0 0; cursor: pointer; font-size: 12px; }
.orch-card { box-shadow: none; }.orch-agent-box.running, .orch-agent-box.done { background: var(--surface-2); border-color: var(--border-light); }
.orch-head { background: var(--bg-2); }.orch-plan-grid { grid-template-columns: repeat(auto-fit,minmax(180px,1fr)); }
.svg-topology-wrap { background: var(--bg-2); }.svg-flow-active { animation-duration: 1.7s; }
.perm-banner, .perm-banner.ready-local { background: var(--surface-2); border-color: var(--border-light); }
.progress-bar { background: var(--text); }.stage-badge { border-color: var(--border-light); color: var(--text); }
.split { gap: 25px; }.list { gap: 10px; }.list-item { background: var(--bg); padding: 16px; }.li-desc { line-height: 1.6; }
dialog { margin: auto; width: min(470px, calc(100vw - 32px)); border: 1px solid var(--border); border-radius: 22px; background: var(--bg); color: var(--text); padding: 28px; box-shadow: var(--shadow); }
dialog::backdrop { background: #0008; backdrop-filter: blur(4px); }.dialog-head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 18px; }.dialog-head h2 { font-size: 21px; font-weight: 600; }dialog p { font-size: 13px; line-height: 1.7; color: var(--muted); margin-bottom: 20px; }dialog select { margin: 9px 0 14px; }.dialog-actions { display: flex; justify-content: flex-end; gap: 10px; margin-top: 26px; }
.toast { position: fixed; bottom: 25px; left: 50%; transform: translateX(-50%); max-width: min(500px,90vw); z-index: 200; padding: 14px 22px; border-radius: 14px; border: 1px solid var(--border); background: var(--surface-2); color: var(--text); font-size: 13px; box-shadow: var(--shadow); }
.build-details { display: grid; grid-template-columns: 120px minmax(0,1fr); gap: 12px; margin: 22px 0; font-size: 12px; }
.build-details dt { color: var(--muted); }.build-details dd { margin: 0; overflow-wrap: anywhere; }.build-details code { font-family: var(--mono); }
@media (min-width: 761px) and (max-height: 740px) { .chat-main.is-home { padding-bottom: 30px; }.hero-mark { width: 72px; height: 60px; margin-bottom: 20px; }.home-welcome { margin-bottom: 27px; }.home-welcome h1 { font-size: 34px; }.quick-actions { margin-top: 20px; } }
@media (max-width: 1000px) { :root { --rail-width: 76px; } .app { grid-template-columns: var(--rail-width) minmax(0,1fr); }.sidebar { padding-left: 14px; padding-right: 14px; }.chat-main.is-home { padding-left: 28px; padding-right: 28px; }.quick-action { padding: 11px 16px; }.quick-actions { gap: 10px; }.topbar { padding: 18px 24px; min-height: 80px; } }
@media (max-width: 760px) {
  .app { grid-template-columns: minmax(0,1fr); }.sidebar { display: none; }.main { padding-bottom: calc(65px + env(safe-area-inset-bottom)); }
  .topbar { min-height: 78px; padding: 16px 19px; gap: 12px; }.pill { padding: 9px 13px; font-size: 12px; }.icon-btn { width: 40px; height: 40px; }
  .view { padding: 6px 20px 25px; }.view.chat-view { padding: 0; }
  .chat-main.is-home { padding: 0 22px 32px; }.hero-mark { width: 72px; height: 60px; margin-bottom: 20px; }.home-welcome { margin-bottom: 28px; }.home-welcome h1 { font-size: 32px; letter-spacing: -1.5px; }.home-welcome p { font-size: 17px; letter-spacing: -.3px; }
  .is-home .composer { min-height: 68px; gap: 5px; padding: 9px; }.is-home .composer textarea { font-size: 15px; }.is-home .submit-command { width: 46px; min-width: 46px; height: 46px; }.composer-attach { width: 38px; min-width: 38px; height: 42px; }.composer-attach svg { width: 19px; height: 19px; }
  .quick-actions { gap: 9px; margin-top: 24px; }.quick-action { font-size: 12px; padding: 11px 14px; min-height: 44px; gap: 8px; }.quick-action svg { width: 17px; height: 17px; }
  .bottom-nav { background: var(--bg-2); padding: 8px 20px calc(8px + env(safe-area-inset-bottom)); gap: 18px; z-index: 60; }
  .bottom-nav-item { min-height: 43px; border-radius: 12px; padding: 10px; color: var(--muted); flex: 0 1 62px; }.bottom-nav-item svg { width: 20px; height: 20px; }.bottom-nav-item.active { color: var(--text); background: var(--surface-3); }
  .messages { padding: 18px 22px; }.composer-wrap { padding: 10px 14px 14px; }.composer { gap: 6px; padding: 7px; }.composer-hint span:first-child { display: none; }.composer-hint { justify-content: center; }.chat-header { margin: 0 22px; }.chat-header-meta { display: none; }
  .page-heading { margin: 12px 0 25px; }.page-heading h1 { font-size: 27px; }.page-heading p { font-size: 13px; }.card { padding: 19px; }.split { flex-direction: column; overflow-y: auto; }.col { flex: none; min-height: 200px; overflow: visible; }.col .list { max-height: 300px; }.reply { min-height: 160px; }.grid { grid-template-columns: 1fr; }.theme-options { gap: 9px; }.theme-swatch { height: 68px; }.theme-option { padding: 7px; }.toast { bottom: 85px; }.orch-plan-grid { grid-template-columns: 1fr; }
}
@media (max-width: 390px) { .chat-main.is-home { padding-left: 16px; padding-right: 16px; }.home-welcome h1 { font-size: 32px; }.home-welcome p { font-size: 15px; }.quick-action { padding: 10px 12px; }.theme-swatch { height: 60px; } }
@media (max-height: 620px) { .chat-main.is-home { overflow-y: auto; justify-content: flex-start; padding-top: 15px; }.hero-mark { width: 60px; height: 50px; margin-bottom: 16px; }.home-welcome { margin-bottom: 20px; }.home-welcome h1 { font-size: 32px; }.quick-actions { margin-top: 18px; margin-bottom: 20px; } }
/* Conversation-first layout: a full-height transcript and compact growing input. */
.composer-toolbar-label { display: none; }
.main.conversation-active .topbar { min-height: 64px; padding: 10px 28px; }
.chat-main:not(.is-home) { max-width: none; height: 100%; }
.chat-main:not(.is-home) .chat-header { min-height: 36px; padding-bottom: 8px; }
.chat-main:not(.is-home) .messages { padding: 16px clamp(24px, 6vw, 96px) 28px; scroll-behavior: auto; overscroll-behavior: contain; overflow-anchor: none; }
.msg { flex-shrink: 0; min-width: 0; }
.msg.assistant, .msg.assistant .bubble, .md { min-width: 0; }
.chat-main:not(.is-home) .composer-wrap { padding: 8px clamp(24px, 6vw, 96px) 12px; flex-shrink: 0; }
.chat-main:not(.is-home) .composer { display: flex; align-items: flex-end; gap: 8px; padding: 8px; border-radius: 24px; min-height: 62px; }
.chat-main:not(.is-home) .composer textarea { min-width: 0; min-height: 44px; height: 44px; max-height: min(132px, 22dvh); padding: 10px 6px; font-size: 16px; line-height: 24px; overflow-y: auto; caret-color: var(--text); }
.chat-main:not(.is-home) .composer-attach, .chat-main:not(.is-home) .submit-command { width: 44px; min-width: 44px; height: 44px; }
.chat-main:not(.is-home) .composer-hint { font-size: 10px; }
.msg.user .bubble { background: var(--text); color: var(--bg); border: 1px solid var(--text); opacity: 1; box-shadow: none; }
.msg.user .bubble .word { color: inherit; }
.msg-copy-btn { min-height: 32px; padding: 5px 9px; color: var(--muted); font-family: var(--sans); }
.msg-copy-btn svg { width: 14px; height: 14px; }
.message-actions { display: flex; margin-top: 4px; }
.md { overflow-wrap: anywhere; }
.md p { margin: 0 0 16px; }
.md h1, .md h2, .md h3, .md h4, .md h5, .md h6 { margin: 24px 0 12px; line-height: 1.35; color: var(--text); }
.md ul, .md ol { margin: 0 0 16px; padding-left: 26px; }
.md li { margin: 5px 0; }.md li > p { margin-bottom: 8px; }
.md blockquote { margin: 16px 0; padding: 2px 0 2px 18px; border-left: 3px solid var(--border-light); color: var(--muted); }
.md blockquote > :last-child { margin-bottom: 0; }
.md hr { border: 0; border-top: 1px solid var(--border); margin: 24px 0; }
.md a { color: var(--text); text-decoration: underline; text-underline-offset: 3px; }
.md .code-block { margin: 18px 0; border: 1px solid var(--border-light); border-radius: 12px; overflow: hidden; background: var(--surface); }
.code-block-header { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 6px 12px; border-bottom: 1px solid var(--border); background: var(--surface-2); color: var(--muted); font: 12px var(--mono); }
.md .code-block pre { margin: 0; padding: 16px; border: 0; border-radius: 0; background: transparent; overflow-x: auto; white-space: pre; font: 13px/1.7 var(--mono); tab-size: 2; }
.md .code-block code { font: inherit; white-space: pre; overflow-wrap: normal; word-break: normal; }
@media (max-width:760px) {
  .main.conversation-active .topbar { min-height: 58px; padding: 8px 16px; }
  .chat-main:not(.is-home) .messages { padding: 12px 18px 24px; gap: 22px; }
  .chat-main:not(.is-home) .composer-wrap { padding: 6px 12px max(8px, env(safe-area-inset-bottom)); }
  .chat-main:not(.is-home) .composer-hint { display: none; }
  .chat-main:not(.is-home) .composer { border-radius: 22px; padding: 6px; }
  .msg { max-width: 92%; }.md { font-size: 15px; }
}
/* No permanent conversation header: controls live in the rail/history panel. */
.rail-chat-controls { display: flex; flex-direction: column; gap: 8px; align-items: center; margin-top: 16px; }
.sidebar > .rail-separator { margin: 20px 0; }
.rail-chat-controls .icon-btn { width: 44px; height: 44px; }
.chat-list { position: fixed; left: var(--rail-width); width: min(340px, calc(100vw - var(--rail-width))); top: 0; bottom: 0; z-index: 65; }
.chat-overlay.open { position: fixed; left: var(--rail-width); }
.rail-chat-details { flex-shrink: 0; max-height: 45dvh; overflow-y: auto; padding: 0 20px 20px; border-bottom: 1px solid var(--border); }
.rail-chat-details h2 { font-size: 18px; font-weight: 550; line-height: 1.5; margin: 8px 0; overflow-wrap: anywhere; }
.chat-item-title { white-space: normal; overflow: visible; text-overflow: clip; overflow-wrap: anywhere; line-height: 1.5; }
.main.conversation-active:has(#view-chat.active) .topbar { position: absolute; top: 10px; right: 18px; min-height: 0; padding: 0; gap: 10px; border-radius: 30px; background: var(--bg); }
.main.conversation-active:has(#view-chat.active) .topbar .spacer { display: none; }
.chat-main:not(.is-home) .messages { padding-top: 76px; scroll-padding-top: 76px; }
.pill { display: inline-flex; align-items: center; justify-content: center; gap: 8px; line-height: 1; white-space: nowrap; width: 136px; min-width: 136px; flex-shrink: 0; }
#status-label { min-width: 64px; text-align: left; }
.pill .dot { flex: 0 0 9px; border-radius: 50%; }
.status-refresh { display: grid; place-items: center; width: 14px; height: 14px; color: var(--muted); }
.status-refresh svg { display: block; width: 14px; height: 14px; }
.pill[aria-busy="true"] .status-refresh { animation: status-spin 1s linear infinite; }
@keyframes status-spin { to { transform: rotate(360deg); } }
.stream-toolbar { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 30px; color: var(--muted); font-size: 12px; }
.stream-toolbar[hidden] { display: none; }.stream-toolbar > div { display: flex; gap: 4px; }.stream-toolbar .btn { font-size: 11px; min-height: 30px; padding: 4px 8px; }
.msg[aria-busy="true"] .md > :last-child::after { content: ''; display: inline-block; width: 5px; height: 14px; margin-left: 5px; border-radius: 2px; background: var(--muted); vertical-align: middle; }
@media (max-width:1000px) and (min-width:761px) { .chat-list { left: var(--rail-width); width: min(340px, calc(100vw - var(--rail-width))); }.chat-overlay.open { left: var(--rail-width); } }
@media (max-width:760px) {
  .chat-list { left: 0; width: min(340px, 90vw); bottom: 0; }.chat-overlay.open { left: 0; }
  .main.conversation-active:has(#view-chat.active) .topbar { top: 8px; right: 12px; gap: 6px; }
  .chat-main:not(.is-home) .messages { padding-top: 68px; scroll-padding-top: 68px; }
  .stream-toolbar { font-size: 11px; }.stream-toolbar .btn { padding: 4px 5px; }
}
@media (min-width:761px) and (max-height:700px) {
  .sidebar { padding-top: 16px; padding-bottom: 16px; }.brand { height: 42px; }.rail-chat-controls { margin-top: 8px; gap: 4px; }.rail-chat-controls .icon-btn { height: 36px; width: 36px; }.sidebar > .rail-separator { margin: 14px 0; }.nav { gap: 6px; }.nav-item { height: 44px; }.rail-account .rail-separator { margin: 14px 0; }.avatar { width: 40px; height: 40px; }
}
.neon-chat-actions { display: flex; flex-wrap: wrap; gap: 8px; margin: 12px 0; }
.neon-chat-approval, .neon-row-preview form { display: flex; flex-direction: column; align-items: flex-start; gap: 12px; margin: 14px 0; }
.neon-chat-approval label, .neon-row-preview label { display: flex; flex-direction: column; gap: 8px; font-size: 13px; line-height: 1.6; max-width: 100%; }
.neon-chat-approval input:not([type="checkbox"]), .neon-row-preview input:not([type="checkbox"]) { width: min(360px, 100%); max-width: 100%; }

/* Color is scoped to SQL and its approval controls, not the whole workspace. */
:root { --sql-keyword:#c4b5fd; --sql-type:#67e8f9; --sql-string:#86efac; --sql-identifier:#fde68a; --sql-number:#fdba74; --sql-comment:#a1a1aa; --review-bg:#101e34; --review-border:#60a5fa; --review-text:#bfdbfe; --review-action:#1d4ed8; }
:root[data-theme="light"] { --sql-keyword:#6d28d9; --sql-type:#0e677d; --sql-string:#166534; --sql-identifier:#854d0e; --sql-number:#9a3412; --sql-comment:#61616b; --review-bg:#eff6ff; --review-border:#2563eb; --review-text:#1e40af; --review-action:#1d4ed8; }
.sql-keyword, .syntax-keyword { color:var(--sql-keyword); font-weight:600; }
.sql-type, .syntax-type { color:var(--sql-type); }
.sql-string, .syntax-string { color:var(--sql-string); }
.sql-identifier, .syntax-identifier { color:var(--sql-identifier); }
.sql-number, .syntax-number { color:var(--sql-number); }
.sql-comment, .syntax-comment { color:var(--sql-comment); font-style:italic; }
.code-block-header [data-copy-code] { color:var(--review-text); background:var(--review-bg); border:1px solid var(--review-border); border-radius:6px; padding:5px 10px; }
.neon-chat-approval { padding:18px; border-left:3px solid var(--review-border); border-radius:10px; background:var(--review-bg); width:100%; box-sizing:border-box; }
.neon-approval-heading { color:var(--review-text); font-weight:650; font-size:14px; }
.neon-confirm-copy { display:flex; gap:10px; align-items:center; flex-wrap:wrap; }
.neon-confirm-copy code { color:var(--review-text); font:600 14px var(--mono); overflow-wrap:anywhere; }
.neon-chat-approval .neon-copy-confirm { background:var(--surface); color:var(--review-text); border:1px solid var(--review-border); }
.neon-chat-approval .neon-execute { background:var(--review-action); color:#fff; }
.neon-chat-approval .neon-execute:hover { background:#1e40af; }
.neon-approval-status { color:var(--review-text); font-size:13px; line-height:1.6; margin:0; }

.neon-check, .neon-chat-approval .neon-check, .neon-row-preview .neon-check { display: flex; flex-direction: row; align-items: flex-start; gap: 10px; font-size: 13px; line-height: 1.7; }
.neon-check input[type="checkbox"] { width: 18px; height: 18px; flex: 0 0 18px; margin-top: 3px; }
.neon-row-preview { margin: 12px 0; font-size: 12px; color: var(--muted); }
.neon-row-preview summary { cursor: pointer; }.neon-row-preview p { margin: 12px 0; }

#wall-dialog .wall-consent { display: flex; align-items: flex-start; gap: 12px; line-height: 1.7; margin: 18px 0; }
#wall-dialog .wall-consent input { width: 18px; height: 18px; flex: 0 0 18px; margin-top: 3px; }
#wall-dialog section { margin-top: 20px; }
#wall-status { border: 1px solid var(--border); border-radius: 12px; padding: 12px 16px; background: var(--surface-2); }
.neon-dialog { width: min(960px, calc(100vw - 32px)); max-width: 960px; max-height: 90dvh; overflow-y: auto; padding: 28px; }
.neon-dialog [hidden] { display: none !important; }.neon-dialog h3 { font-size: 19px; line-height: 1.5; margin: 20px 0 12px; }.neon-dialog p { line-height: 1.65; }.neon-dialog code { overflow-wrap: anywhere; }
.neon-eyebrow { color: var(--muted); font-size: 10px; letter-spacing: 1.5px; }.neon-intro { color: var(--muted); margin: 14px 0 22px; }
.neon-plug { background: #14753f; color: #fff; border-color: #14753f; }.neon-plug:hover { background: #105c32; border-color: #105c32; }.neon-plug svg { width: 18px; height: 18px; }

.latest-message-notice { display:flex;align-items:center;justify-content:center;gap:8px;flex-wrap:wrap;padding:9px 12px;border:1px solid var(--review-border);border-radius:12px;background:var(--review-bg);color:var(--review-text);font-size:12px; }
.latest-message-notice[hidden] { display:none; }.delivery-state { color:var(--review-text);font-size:11px; }
.hosted-workspace-note { padding:14px;border:1px solid var(--border);border-radius:10px;font-size:13px;line-height:1.7;color:var(--muted); }
.code-actions { display:flex; gap:6px; align-items:center; flex-wrap:wrap; }
.code-block-header { flex-wrap:wrap; }
.stream-toolbar { padding:9px 12px; border:1px solid var(--review-border); border-radius:12px; background:var(--review-bg); color:var(--review-text); align-items:center; }
.stream-toolbar #stream-status { max-width:70%; line-height:1.5; }
.stream-toolbar[data-state="running"] #stream-status::before, .work-orbit { content:''; display:inline-block; width:10px; height:10px; border:2px solid var(--review-border); border-right-color:transparent; border-radius:50%; margin-right:7px; animation:status-spin 1s linear infinite; }
.stream-toolbar[data-state="done"], .work-success { color:#15803d; }
:root:not([data-theme="light"]) .stream-toolbar[data-state="done"], :root:not([data-theme="light"]) .work-success { color:#86efac; }
.stream-toolbar[data-state="error"], .work-error { color:var(--review-text); }
.message-work-state { display:flex; gap:6px; align-items:center; font-size:12px; color:var(--review-text); margin:8px 0; }
.message-work-state.work-success { color:#15803d; }
.work-placeholder { color:var(--muted); font-size:13px; min-width:min(440px,100%); }
.work-placeholder .typing { display:inline-flex; gap:4px; margin-right:10px; }
.work-skeleton { display:grid; gap:10px; width:min(440px,100%); margin:18px 0; }
.work-skeleton i { display:block; height:9px; border-radius:6px; background:linear-gradient(90deg,var(--border),var(--border-light),var(--border)); background-size:200% 100%; animation:work-shimmer 1.8s ease-in-out infinite; }
.work-skeleton i:nth-child(2) { width:84%; }.work-skeleton i:nth-child(3) { width:58%; }
.orch-agent-box.done { border-color:#15803d; }.stage-ready { color:#15803d; border-color:#15803d; }
:root:not([data-theme="light"]) .stage-ready { color:#86efac; border-color:#86efac; }
.neon-saved-options { margin:16px 0; font-size:13px; }.neon-saved-options summary { cursor:pointer; }.neon-saved-options label,.neon-saved-options p { margin:12px 0; }
@keyframes work-shimmer { to { background-position:-200% 0; } }
@media(prefers-reduced-motion:reduce) { .work-skeleton i,.work-orbit,.stream-toolbar[data-state="running"] #stream-status::before { animation:none; } }
@media(max-width:760px) { .stream-toolbar { flex-wrap:wrap; }.stream-toolbar #stream-status { max-width:100%; }.code-actions { gap:2px; } }

.neon-warning { border-left: 3px solid #a86800; padding-left: 12px; line-height: 1.7; font-size: 13px; }.neon-warning:empty { display: none; }.neon-progress { color: var(--muted); padding: 16px; border: 1px dashed var(--border-light); border-radius: 12px; font-size: 13px; }
@media(max-width:760px) { .neon-dialog { padding: 18px; }.neon-dialog .dialog-actions { flex-wrap: wrap; }.neon-dialog .btn { max-width: 100%; white-space: normal; } }
@media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation: none !important; transition: none !important; scroll-behavior: auto !important; } }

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
  if (tab === 'settings') hydrateSettingsView();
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
    body: JSON.stringify({ assistant_msg_id: assistantMsgId, message, skill_ids: skillIds }),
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

fetchDeskState().catch(() => { renderActiveChat(); notify('Could not load your workspace. Check the connection in Settings.'); });
checkBrainHealth();
setInterval(checkBrainHealth, 30000);
"##;

const HTML_TEMPLATE: &str = r##"<!doctype html>
<html lang="en" data-ui-design="monochrome-workspace-v2" data-ui-fingerprint="__UI_FINGERPRINT__" data-source-revision="__SOURCE_REVISION__">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1, interactive-widget=resizes-content" />
  <title>mosh-desk — Your AI workspace</title>
  <meta name="description" content="A quiet space for powerful ideas. Your local AI workspace for conversations, agents, and projects." />
  <script>try{const p=localStorage.getItem("mosh-desk-theme");document.documentElement.dataset.theme=(p==="light"||p==="dark")?p:(matchMedia("(prefers-color-scheme: light)").matches?"light":"dark");}catch{document.documentElement.dataset.theme=matchMedia("(prefers-color-scheme: light)").matches?"light":"dark";}</script>
  <style>__STYLE__</style>
</head>
<body>
<div class="app">
  <a class="skip-link" href="#main-content">Skip to command input</a>
  <aside class="sidebar" aria-label="Workspace navigation">
    <button class="brand" data-home aria-label="mosh-desk home" title="mosh-desk">__MARK__</button>
    <div class="rail-chat-controls">
      <button class="icon-btn history-trigger" id="mobile-list-btn" aria-label="Open chat history" aria-controls="chat-list" aria-expanded="false" title="Chat history">__IC_HISTORY__</button>
      <button class="icon-btn" id="header-new-chat-btn" aria-label="New chat" title="New chat">__IC_PLUS__</button>
    </div>
    <div class="rail-separator"></div>
    <nav class="nav" aria-label="Main navigation">
      <button type="button" class="nav-item active" data-home data-tab="chat" aria-label="Home" aria-current="page"><span class="nav-icon">__IC_HOME__</span><span class="nav-tooltip">Home</span></button>
      <button type="button" class="nav-item" data-tab="agents" aria-label="Agents"><span class="nav-icon">__IC_CUBE__</span><span class="nav-tooltip">Agents</span></button>
      <button type="button" class="nav-item" data-tab="activity" aria-label="Activity"><span class="nav-icon">__IC_CHART__</span><span class="nav-tooltip">Activity</span></button>
    </nav>
    <div class="rail-account">
      <div class="rail-separator"></div>
      <button class="avatar" data-tab="settings" id="user-avatar" aria-label="Profile and settings" title="Profile and settings">N</button>
    </div>
  </aside>

      <aside class="chat-list" id="chat-list" aria-label="Chat history" inert>
        <div class="chat-list-head">
          <div class="chat-list-title">Your chats</div><button class="icon-btn" id="close-chats-btn" aria-label="Close chat history">__IC_CLOSE__</button>
          <button class="btn sm" id="new-chat-btn">__IC_PLUS__ New</button>
        </div>
        <div class="rail-chat-details"><span class="hint">Current conversation</span><h2 id="chat-header-title">Mosh Desk</h2><p id="chat-header-sub" class="hint"></p></div>
        <div class="chat-list-items" id="chat-list-items"></div>
      </aside>
      <div class="chat-overlay" id="chat-overlay"></div>


  <main class="main" id="main-content" tabindex="-1">
    <div class="topbar">
      <h2 id="topbar-title" class="sr-only">Home · mosh-desk</h2>
      <div class="spacer"></div>
      <button class="pill" id="status-pill" aria-label="Check brain connection" title="Check brain connection"><span class="dot"></span><span id="status-label" role="status">Connecting</span><span class="status-refresh" aria-hidden="true">__IC_REFRESH__</span></button>
      <button class="icon-btn settings-trigger" data-tab="settings" aria-label="Settings" title="Settings">__IC_SETTINGS__</button>
    </div>

    <!-- CHAT VIEW -->
    <section class="view chat-view active" id="view-chat">

      <div class="chat-main is-home">
        <div class="home-welcome" id="home-welcome">
          <div class="hero-mark">__MARK__</div>
          <h1>Hello, <span id="greeting-name">there</span></h1>
          <p>What do you want mosh to do today?</p>
        </div>
        <div class="messages" id="messages" role="log" aria-label="Conversation" aria-live="off"></div>

        <div class="composer-wrap" id="composer-wrap">
          <div id="latest-message-notice" class="latest-message-notice" hidden><span role="status">New content below</span><button type="button" class="btn sm" id="latest-prompt-jump">Go to latest message</button><button type="button" class="btn ghost sm" id="disable-latest-prompt">Don’t show again</button><button type="button" class="btn ghost sm" id="dismiss-latest-prompt" aria-label="Dismiss new-message prompt">×</button></div>
          <div class="stream-toolbar" id="stream-toolbar" hidden><span id="stream-status" role="status">Mosh is writing…</span><div><button type="button" class="btn ghost sm" id="jump-latest-btn">Jump to latest</button><button type="button" class="btn ghost sm" id="reveal-now-btn">Show now</button></div></div>
          <div class="skill-chips" id="pending-skills" style="display:none"></div>
          <div class="composer">
            <input type="file" id="skill-file-input" multiple accept=".md,.txt,.json,.js,.html,.css,.rs,.py,.toml,.yaml,.yml,.csv" hidden />
            <button type="button" class="composer-attach" id="skill-btn" aria-label="Attach skill files" title="Attach skill files">__IC_SPARKLE__</button>
            <button type="button" class="composer-attach" id="wall-open" aria-label="Open Arena Wall" title="Arena Wall · manual provider bridge"><svg class="wall-glyph" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="3"/><path d="M3 9h18M3 15h18M9 3v6m6 0v6m-6 0v6"/></svg></button>
            <textarea id="chat-input" rows="1" aria-label="Ask mosh anything" aria-describedby="composer-help" placeholder="Ask mosh anything..."></textarea>
            <span class="composer-toolbar-label">Skills &amp; context</span>
            <button type="button" class="submit-command" id="send-btn" aria-label="Send message" title="Send message">__IC_ARROW__</button>
          </div>
          <div class="composer-hint" id="composer-help"><span>Attach skills with the sparkle or drop files here</span><span>Enter to send · Shift + Enter for a new line</span></div>
        </div>
        <div class="quick-actions" id="quick-actions">
          <button class="quick-action" id="create-agent-action">__IC_ZAP__<span>Create agent</span></button>
          <button class="quick-action" data-tab="tools">__IC_CUBE__<span>Run a tool</span></button>
          <button class="quick-action" data-tab="files">__IC_FOLDER__<span>Open project</span></button>
        </div>
      </div>
    </section>

    <!-- AGENTS VIEW -->
    <section class="view" id="view-agents" style="overflow-y:auto">
      <header class="page-heading"><h1>Your agents</h1><p>Specialists for whatever comes next. You stay in control.</p></header>
      <div class="card" style="margin-bottom:14px">
        <div class="row" style="justify-content:space-between;margin-bottom:16px"><h3 style="margin:0">Local specialists <span class="tag" id="nav-agents-badge">0/13</span></h3><button class="btn ghost" onclick="openAgentPicker()">__IC_PLUS__ Add agent</button></div>
        <p id="hosted-agents-note" style="font-size:12px;color:var(--muted);margin-bottom:12px">
          Agents run locally and connect through mosh-desk. We always ask before downloading anything from GitHub.
        </p>
        <div class="grid" id="local-agents-grid"></div>
      </div>

      <details class="advanced-panel"><summary>Brain connection &amp; research tools</summary><div class="split" style="overflow:visible">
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
      </details>
    </section>

    <!-- TOOLS VIEW -->
    <section class="view" id="view-tools">
      <header class="page-heading"><h1>A tool for every task</h1><p>Explore the toolkit. Choose a tool, give it input, and run it.</p></header>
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
      <header class="page-heading"><h1>Your workspace</h1><p>Projects, generated files, and the skills you bring along.</p><button class="text-link" data-tab="tools">Explore tools →</button></header>
      <div class="card" style="margin-bottom:14px"><h3>Project folder · selected chat</h3><p id="project-workspace-status" class="hint" role="status" style="overflow-wrap:anywhere">Select a chat to inspect its project.</p><button type="button" class="btn ghost" id="create-project-btn" disabled>Create project folder</button><p class="hint">Folder setup only. File access, editing, terminal execution and app preview are not enabled yet.</p></div>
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
      <header class="page-heading"><h1>Workspace activity</h1><p>A clear record of what happened, and when.</p><div class="section-tabs"><button data-tab="activity">Activity</button><button data-tab="usage">Usage</button></div></header>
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
      <header class="page-heading"><h1>Usage & insights</h1><p>Your workspace, by the numbers.</p><div class="section-tabs"><button data-tab="activity">Activity</button><button data-tab="usage">Usage</button></div></header>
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
      <header class="page-heading"><h1>Make it yours</h1><p>A workspace that works the way you do.</p></header>
      <div class="settings-layout">
      <div class="card appearance-card">
        <h3>Appearance</h3>
        <p class="settings-description">One workspace. Two perspectives.</p>
        <div class="theme-options" role="group" aria-label="Color theme">
          <button class="theme-option" data-theme-choice="light" aria-pressed="false"><span class="theme-swatch light-swatch"><i></i><b></b></span>Light</button>
          <button class="theme-option" data-theme-choice="dark" aria-pressed="false"><span class="theme-swatch dark-swatch"><i></i><b></b></span>Dark</button>
          <button class="theme-option" data-theme-choice="system" aria-pressed="true"><span class="theme-swatch system-swatch"><i></i><b></b></span>System</button>
        </div>
        <p class="hint">Your preference is saved on this device. System follows your device settings.</p>
      </div>
      <div class="card"><h3>Reading &amp; notifications</h3><label class="neon-check"><input type="checkbox" id="latest-prompt-setting" /> Show the “Go to latest message” prompt when new content arrives below</label><p class="hint">Dismiss a prompt for the current turn, or disable it here. Manual Jump to latest and work status stay available.</p></div>
      <div class="card"><h3>Response streaming</h3><p class="settings-description">A calmer reading pace without slowing down generation or saving.</p><div class="field"><label for="stream-speed">Reading speed</label><select id="stream-speed"><option value="calm">Calm</option><option value="balanced">Balanced</option><option value="instant">Instant</option></select><span class="hint">Saved on this device. Show now skips the animation for the current reply. Reduced motion and background tabs show text immediately.</span></div></div>
      <div class="card" style="max-width:620px">
        <h3>Mosh Brain Connection</h3>
        <div class="field">
          <label for="set-brain-url">Mosh Brain Server URL</label>
          <input id="set-brain-url" placeholder="https://mosh-workforce.onrender.com" />
          <span class="hint">Mosh Desk connects here for planning, streaming chat, and forwarding local <code>/agents</code> gateway requests.</span>
        </div>
        <div class="field">
          <label for="set-user">Display User</label>
          <input id="set-user" placeholder="local" />
        </div>
        <div class="field">
          <label for="set-token">Auth Token (Optional)</label>
          <input id="set-token" type="password" placeholder="(not set)" />
        </div>
        <div class="row">
          <button class="btn" onclick="saveDeskSettings()">Save &amp; Verify</button>
          <span id="set-saved-msg" style="font-size:12px;color:var(--success)"></span>
        </div>
      </div>
      <div class="card build-card"><h3>About this build</h3><p class="hint">This identifies the executable serving this page—not another checkout or an old terminal process.</p><dl class="build-details"><dt>App</dt><dd>mosh-desk __APP_VERSION__</dd><dt>Design</dt><dd>Monochrome workspace v2</dd><dt>UI fingerprint</dt><dd><code>__UI_FINGERPRINT__</code></dd><dt>Source</dt><dd><code>__SOURCE_REVISION__</code></dd></dl><p class="hint">If you see the old teal dashboard: stop that process, update your checkout, and run <code>make desk</code> again. No chats or skills need to be deleted.</p></div>
      <div class="card workspace-links"><h3>Workspace</h3><div class="row"><button class="btn ghost" data-tab="files">__IC_FOLDER__ Projects &amp; files</button><button class="btn ghost" data-tab="tools">__IC_CUBE__ Tools</button><button class="btn ghost" data-tab="usage">__IC_CHART__ Usage</button></div><p class="hint">mosh-desk · Rust-native local workspace</p><span id="foot-url" class="hint"></span><span id="foot-user" class="sr-only"></span></div>
      </div>
    </section>
  </main>

  <nav class="bottom-nav" aria-label="Mobile navigation">
    <button type="button" class="bottom-nav-item active" data-home data-tab="chat" aria-label="Home" aria-current="page">__IC_HOME__</button>
    <button type="button" class="bottom-nav-item" id="mobile-history-btn" aria-label="Open chat history" aria-controls="chat-list" aria-expanded="false">__IC_HISTORY__</button>
    <button type="button" class="bottom-nav-item" data-tab="agents" aria-label="Agents">__IC_CUBE__</button>
    <button type="button" class="bottom-nav-item" data-tab="activity" aria-label="Activity">__IC_CHART__</button>
    <button type="button" class="bottom-nav-item" data-tab="settings" aria-label="Settings">__IC_SETTINGS__</button>
  </nav>
  <dialog id="wall-dialog" aria-labelledby="wall-title" class="neon-dialog">
    <div class="dialog-head"><div><span class="neon-eyebrow">MANUAL PROVIDER BRIDGE</span><h2 id="wall-title">Arena Wall</h2></div><button class="icon-btn" id="wall-close" aria-label="Close Arena Wall">__IC_CLOSE__</button></div>
    <p>Send a hard problem from this chat, then tell your Arena conversation <b>“check the wall”</b>. Arena fetches the prompt and returns an answer when you ask. This is not an always-on Arena connection.</p>
    <p class="hint">Answers are assistant text only. They cannot authorize agents, tools, deployments or SQL. Pairing identifies the holder of a scoped secret, not a verified Arena hostname.</p>
    <p id="wall-status" role="status">Not paired</p>
    <section id="wall-pair-stage"><label class="wall-consent"><input type="checkbox" id="wall-consent" /> I approve pairing this chat with the configured Mosh server for 30 minutes.</label><div class="dialog-actions"><button class="btn" id="wall-pair">Start wall · pair this chat</button></div><p class="hint">Server setup required: WALL_OWNER_KEY on the brain and matching MOSH_WALL_OWNER_KEY plus a pinned MOSH_WALL_URL on the desk. Keys stay in process environment, never saved desk settings.</p></section>
    <section id="wall-bundle-stage" hidden><h3>Private worker pairing</h3><p>Download this one-time bundle and securely transfer it to the authorized worker environment. Do not paste its token into chat or commit it. Only its holder can read and answer this wall. Closing this dialog clears the bundle from this tab.</p><div class="dialog-actions"><button class="btn ghost" id="wall-download">Download private pairing bundle</button></div></section>
    <section id="wall-send-stage" hidden><div class="field"><label for="wall-prompt">Problem for Arena</label><textarea id="wall-prompt" rows="5" maxlength="24000" placeholder="Describe the hard problem you want to send…"></textarea></div><button class="btn ghost" id="wall-preview">Preview this chat’s memory &amp; skills</button><div class="field"><label for="wall-context">Exact context preview (nothing is shared by default)</label><textarea id="wall-context" rows="5" readonly></textarea></div><label class="wall-consent"><input type="checkbox" id="wall-share" /> Include the context shown above with this prompt.</label><p class="hint">Review for secrets before sending. Database URLs are redacted, but arbitrary secrets are not automatically detectable. Only the selected chat is used. Pairing does not send any prompt.</p><div class="dialog-actions"><button class="btn" id="wall-send">Send to wall · wait for Arena</button></div></section>
    <p class="neon-warning" id="wall-error" role="alert"></p><div class="dialog-actions"><button class="btn ghost" id="wall-revoke" hidden>Revoke wall &amp; cancel pending request</button></div>
  </dialog>
  <dialog id="neon-dialog" aria-labelledby="neon-title">
    <div class="dialog-head"><h2 id="neon-title">Connect to Neon</h2><button class="icon-btn" id="neon-close" aria-label="Close private connection prompt">__IC_CLOSE__</button></div>
    <p>Paste the connection string privately. Everything else—inspection, planning, changes and SQL approval—happens in your chat.</p>
    <div class="field"><label for="neon-connection">Neon PostgreSQL connection string</label><input type="password" id="neon-connection" autocomplete="off" spellcheck="false" placeholder="postgresql://user:password@ep-example.neon.tech/neondb?sslmode=require" /></div>
    <details class="neon-saved-options"><summary>Saved connection options</summary><p class="hint">Optional: save privately in this computer’s OS Secret Service keyring (requires secret-tool and an unlocked desktop keyring). Never saved in chat or browser storage. Reusing still requires your connection consent.</p><label class="neon-check"><input type="checkbox" id="neon-save-connection" /> Save this connection securely for this chat</label><label class="neon-check"><input type="checkbox" id="neon-use-saved" /> Use the saved connection instead of pasting</label><button type="button" class="btn ghost sm" id="neon-forget-saved">Forget saved connection</button></details>
    <label class="neon-check"><input type="checkbox" id="neon-access-consent" /> I grant connection and read-only schema inspection access. This does not approve row-data sharing or SQL changes.</label>
    <p class="hint">Use a least-privilege role. Verified TLS is required. Active credentials stay in expiring local process memory—not chat, model prompts or browser storage. Saving to the OS keyring is optional below. Uses the bundled local /agents/neon_db agent; no GitHub download. URLs with channel_binding=require are rejected because this connector cannot enforce it; never weaken that policy without authorization.</p>
    <p id="neon-error" class="neon-warning" role="alert"></p>
    <div class="dialog-actions"><button class="btn neon-plug" id="neon-plug">Plug in · inspect schema</button></div>
  </dialog>
  <dialog id="agent-picker" aria-labelledby="agent-picker-title">
    <div class="dialog-head"><h2 id="agent-picker-title">Add a specialist</h2><button class="icon-btn" id="close-agent-picker" aria-label="Close agent picker">__IC_CLOSE__</button></div>
    <p>Choose an agent for your workspace. You’ll confirm before anything is downloaded.</p>
    <label for="agent-choice">Specialist</label><select id="agent-choice"></select>
    <p class="hint" id="agent-choice-description"></p>
    <div class="dialog-actions"><button class="btn ghost" id="cancel-agent-picker">Cancel</button><button class="btn" id="confirm-agent-picker">Download agent</button></div>
  </dialog>
  <div class="toast" id="desk-notice" role="status" hidden></div>
</div>

<script>__MARKDOWN_VENDOR__</script>
<script>
const ICONS = __ICONS_JSON__;
__SCRIPT__
__NEON_SCRIPT__
__WALL_SCRIPT__
</script>
<script>
(async()=>{try{const r=await fetch('/auth/me');if(!r.ok)return;const data=await r.json();if(!data.account)return;
const bar=document.createElement('div');bar.style.cssText='position:fixed;right:18px;bottom:10px;z-index:1000;padding:7px 12px;border-radius:10px;background:#18181b;color:#fafafa;font:12px system-ui;display:flex;gap:12px;align-items:center';
if(document.documentElement.dataset.workspaceHost==='brain')document.getElementById('wall-open').hidden=true;
const user=document.createElement('span');user.textContent='GitHub · '+data.account.login;bar.appendChild(user);
const originalFetch=window.fetch;window.fetch=async(...args)=>{const response=await originalFetch(...args);if(response.status===401 && String(args[0]).startsWith('/'))location.replace('/');return response;};
const target=document.querySelector('#view-settings .settings-layout');if(target){bar.style.cssText='padding:18px;border:1px solid var(--border);border-radius:12px;display:flex;justify-content:space-between;align-items:center;gap:12px';target.prepend(bar);}
const button=document.createElement('button');button.textContent='Sign out';button.style.cssText='background:#fafafa;color:#18181b;border:0;border-radius:6px;padding:5px 9px;cursor:pointer';button.onclick=async()=>{button.disabled=true;try{await fetch('/auth/logout',{method:'POST'});}finally{location.href='/';}};bar.appendChild(button);if(!target)document.body.appendChild(bar);
for(const id of ['set-user','set-token','set-brain-url']){const el=document.getElementById(id);if(el){el.disabled=true;el.closest('.card').hidden=true;}}
}catch{}})();
</script></body>
</html>
"##;

pub fn index() -> String {
    HTML_TEMPLATE
        .replace("__UI_FINGERPRINT__", crate::build_info::UI_FINGERPRINT)
        .replace("__SOURCE_REVISION__", crate::build_info::SOURCE_REVISION)
        .replace("__APP_VERSION__", crate::build_info::VERSION)
        .replace("__MARK__", MARK)
        .replace("__IC_DATABASE__", &ic("database"))
        .replace("__IC_HOME__", &ic("home"))
        .replace("__IC_CUBE__", &ic("cube"))
        .replace("__IC_FOLDER__", &ic("folder"))
        .replace("__IC_ARROW__", &ic("arrow-up"))
        .replace("__IC_SPARKLE__", &ic("sparkles"))
        .replace("__IC_ZAP__", &ic("zap"))
        .replace("__IC_HISTORY__", &ic("panel-left"))
        .replace("__IC_CLOSE__", &ic("x"))
        .replace("__STYLE__", STYLE)
        .replace("__MARKDOWN_VENDOR__", include_str!("vendor/markdown-it-15.0.3.min.js"))
        .replace("__SCRIPT__", SCRIPT)
        .replace("__NEON_SCRIPT__", include_str!("neon_ui.js"))
        .replace("__WALL_SCRIPT__", include_str!("wall_ui.js"))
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


#[cfg(test)]
mod tests {
    #[test]
    fn renders_monochrome_workspace_without_unresolved_placeholders() {
        let html = super::index();
        for placeholder in ["__MARK__", "__STYLE__", "__SCRIPT__", "__ICONS_JSON__", "__IC_HOME__", "__IC_CUBE__", "__UI_FINGERPRINT__", "__SOURCE_REVISION__", "__APP_VERSION__", "__MARKDOWN_VENDOR__"] {
            assert!(!html.contains(placeholder), "unresolved {placeholder}");
        }
        assert!(html.contains("mosh-desk — Your AI workspace"));
        assert!(html.contains("data-theme-choice=\"system\""));
        assert!(html.contains("prefers-color-scheme"));
        assert!(html.contains("prefers-reduced-motion"));
        assert!(html.contains("aria-label=\"Ask mosh anything\""));
        assert!(html.contains("id=\"agent-picker\""));
        assert!(html.contains("data-ui-design=\"monochrome-workspace-v2\""));
        assert!(!html.contains("Local Rust workspace connected to"));
        assert!(!html.contains("#2dd4bf"));
        assert!(!html.contains("👋"));
        assert!(!html.contains("__NEON_SCRIPT__"));
        assert!(html.contains("id=\"neon-dialog\""));
    }

    #[test]
    fn primary_icons_and_geometric_brand_are_self_contained() {
        for name in ["home", "cube", "folder", "arrow-up", "sparkles", "chart-bar"] {
            assert!(super::ic(name).contains("<svg"), "missing icon {name}");
        }
        assert!(super::MARK.contains("currentColor"));
    }
}
