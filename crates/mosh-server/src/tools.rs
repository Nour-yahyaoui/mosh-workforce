//! Mosh — Tool Ecosystem.
//!
//! Every reusable capability an agent can call: the `Tool` shape, the registry lookup, and
//! the API's listing. One file of thirty handlers could not stay inside the size ratchet, so
//! `tools/` holds the catalogue as data (`text_tools`, `tool_catalog`) and the handlers by
//! family (`text_checks`, `data_checks`, `misc_checks`).

use serde_json::{json, Value};

mod data_checks;
mod misc_checks;
mod text_checks;
mod text_tools;
mod tool_catalog;

pub(crate) use data_checks::*;
pub(crate) use misc_checks::*;
pub(crate) use text_checks::*;

/// A single tool parameter description.
pub struct ToolParam {
    pub name: &'static str,
    pub kind: &'static str,
    pub required: bool,
    pub description: &'static str,
}

/// A registered, reusable tool.
pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub params: &'static [ToolParam],
    pub run: fn(&Value) -> Result<Value, String>,
}

/// The central registry of Mosh tools, assembled from its two halves.
pub fn registry() -> Vec<Tool> {
    let mut all = text_tools::registry();
    all.extend(tool_catalog::registry());
    all
}

pub fn get(id: &str) -> Option<Tool> {
    registry().into_iter().find(|t| t.id == id)
}

/// Invoke a tool by id with a JSON argument object.
pub fn invoke(id: &str, args: &Value) -> Result<Value, String> {
    let tool = get(id).ok_or_else(|| format!("unknown tool: {}", id))?;
    (tool.run)(args)
}

/// Serialise a tool for the API listing.
pub fn tool_json(t: &Tool) -> Value {
    json!({
        "id": t.id,
        "name": t.name,
        "description": t.description,
        "category": t.category,
        "params": t.params.iter().map(|p| json!({
            "name": p.name,
            "kind": p.kind,
            "required": p.required,
            "description": p.description,
        })).collect::<Vec<_>>(),
    })
}

// ---------------------------------------------------------------------------
// Tool handlers
// ---------------------------------------------------------------------------

pub(crate) fn arg<'a>(args: &'a Value, key: &str) -> Option<&'a Value> {
    args.get(key)
}

pub(crate) fn need_str(args: &Value, key: &str) -> Result<String, String> {
    arg(args, key)
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .ok_or_else(|| format!("missing or invalid string argument: {}", key))
}

pub(crate) fn opt_str(args: &Value, key: &str, default: &str) -> String {
    arg(args, key)
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| default.to_string())
}

pub(crate) fn opt_num(args: &Value, key: &str, default: i64) -> i64 {
    arg(args, key)
        .and_then(|v| v.as_i64())
        .unwrap_or(default)
}
