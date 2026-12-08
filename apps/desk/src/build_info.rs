//! Identify the actual running executable, not a preview or a Git checkout.
use serde_json::{json, Value};

pub const DESIGN: &str = "monochrome-workspace-v2";
pub const UI_FINGERPRINT: &str = env!("MOSH_UI_FINGERPRINT");
pub const SOURCE_REVISION: &str = env!("MOSH_BUILD_REVISION");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn details() -> Value {
    json!({
        "service": "mosh-desk",
        "version": VERSION,
        "design": DESIGN,
        "ui_fingerprint": UI_FINGERPRINT,
        "source_revision": SOURCE_REVISION,
        "executable": std::env::current_exe().ok().map(|path| path.display().to_string()),
    })
}

pub fn description() -> String {
    format!("mosh-desk {VERSION} | {DESIGN} | UI {UI_FINGERPRINT} | source {SOURCE_REVISION}")
}
