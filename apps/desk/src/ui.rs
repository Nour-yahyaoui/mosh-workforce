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
    "maximize-2",
    "minimize-2",
    "download",
    "external-link",
    "file-code",
    "git-branch",
    "loader",
    "chevrons-up-down",
    "panel-right",
    "sun",
    "moon",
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
        // Drawn here rather than taken from the icon set so the pair is guaranteed to have the
        // same weight: a sun and a moon that disagree about stroke width look like two icons.
        "sun" => Some(r#"<circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>"#),
        "moon" => Some(r#"<path d="M20.5 14.2A8.5 8.5 0 0 1 9.8 3.5a8.5 8.5 0 1 0 10.7 10.7Z"/>"#),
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

const STYLE: &str = include_str!("ui/style.css");

const SCRIPT: &str = include_str!("ui/app.js");

/// The output surface: artifacts, the trace line and the preview panel.
const OUTPUT: &str = include_str!("ui/output.js");

/// Diagram rendering: Mermaid on demand, and SVG rebuilt from an allow-list.
const DIAGRAMS: &str = include_str!("ui/diagram.js");

const HTML_TEMPLATE: &str = include_str!("ui/index.html");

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
        .replace("__IC_MAXIMIZE__", &ic("maximize-2"))
        .replace("__STYLE__", STYLE)
        .replace("__MARKDOWN_VENDOR__", include_str!("vendor/markdown-it-15.0.3.min.js"))
        .replace("__SCRIPT__", SCRIPT)
        .replace("__OUTPUT_SCRIPT__", OUTPUT)
        .replace("__DIAGRAM_SCRIPT__", DIAGRAMS)
        .replace("__MERMAID_LIB__", crate::vendor_assets::MERMAID_PATH)
        .replace("__NEON_SCRIPT__", include_str!("neon_ui.js"))
        .replace("__WALL_SCRIPT__", include_str!("wall_ui.js"))
        .replace("__ICONS_JSON__", &build_icons_json())
        .replace("__I18N_JSON__", &mosh_i18n::bundle_json())
        .replace("__IC_BRAIN__", &ic("brain"))
        .replace("__IC_CHAT__", &ic("message-circle"))
        .replace("__IC_USERS__", &ic("users"))
        .replace("__IC_WRENCH__", &ic("wrench"))
        .replace("__IC_FILE__", &ic("file-text"))
        .replace("__IC_ACTIVITY__", &ic("activity"))
        .replace("__IC_CHART__", &ic("chart-bar"))
        .replace("__IC_SETTINGS__", &ic_or("settings", "key"))
        .replace("__IC_REFRESH__", &ic("refresh-cw"))
        .replace("__IC_MOON__", &ic("moon"))
        .replace("__IC_SUN__", &ic("sun"))
        .replace("__IC_PLUS__", &ic("plus"))
        .replace("__IC_UPLOAD__", &ic_or("upload", "plus"))
        .replace("__IC_SEND__", &ic("send"))
}


#[cfg(test)]
mod tests {
    #[test]
    fn renders_monochrome_workspace_without_unresolved_placeholders() {
        let html = super::index();
        for placeholder in ["__MARK__", "__STYLE__", "__SCRIPT__", "__ICONS_JSON__", "__I18N_JSON__", "__IC_HOME__", "__IC_CUBE__", "__UI_FINGERPRINT__", "__SOURCE_REVISION__", "__APP_VERSION__", "__MARKDOWN_VENDOR__"] {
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
