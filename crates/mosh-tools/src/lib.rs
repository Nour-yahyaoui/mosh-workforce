//! mosh-tools — Tool implementations.
//!
//! Read-only first. A tool here takes arguments from a model, resolves every path through
//! [`mosh_sandbox::Jail`] before touching the filesystem, and returns text the model can read.
//! It does not decide whether it is allowed to run — that is the caller's policy, and it is the
//! reason this layer has no approvals in it.
//!
//! Three tools, chosen because they are what reading a project actually needs: see what is here,
//! read one file, and search for a string. Writing and commands come later, and both need an
//! approval path that does not exist yet.
//!
//! **Output is untrusted.** A file may contain anything, including text that reads like an
//! instruction. Every result carries `untrusted: true`, and the agent loop is responsible for
//! telling the model that a file is data — this crate can only be honest about what it returns.

pub mod read;
pub mod schema;
pub mod search;
pub mod tree;

use mosh_sandbox::Jail;
use mosh_types::{MoshError, MoshResult};
use serde_json::{json, Value};

/// What a tool call returns to the model: text, and the fact that it is not an instruction.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolOutput {
    pub text: String,
    pub untrusted: bool,
    /// True when the cap cut the result. The model is told, because a silently truncated file
    /// is a file the model will reason about as if it had seen all of it.
    pub truncated: bool,
}

impl ToolOutput {
    pub fn trusted(text: &str) -> ToolOutput {
        ToolOutput { text: text.to_string(), untrusted: false, truncated: false }
    }

    pub fn untrusted(text: &str) -> ToolOutput {
        ToolOutput { text: text.to_string(), untrusted: true, truncated: false }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "ok": true,
            "text": self.text,
            "untrusted": self.untrusted,
            "truncated": self.truncated,
        })
    }
}

/// The names a model may call. One list, so a caller cannot route a name this crate does not
/// implement and a model cannot discover a tool that does not exist.
pub const TOOL_NAMES: &[&str] = &["list_dir", "read_file", "search"];

/// Dispatch a call by name, with the arguments the model sent.
///
/// An unknown name is a request error, not a panic: a model that invents `run_shell` must get a
/// refusal it can read, because the next thing it does is retry differently.
pub fn call(jail: &Jail, name: &str, arguments: &Value) -> MoshResult<ToolOutput> {
    match name {
        "list_dir" => tree::list_dir(jail, arguments),
        "read_file" => read::read_file(jail, arguments),
        "search" => search::search(jail, arguments),
        other => Err(MoshError::InvalidInput(format!(
            "unknown tool {other:?}; available: {}",
            TOOL_NAMES.join(", ")
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_tool_is_refused_with_the_list_of_real_ones() {
        let root = std::env::temp_dir().join(format!("mosh-tools-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("temp root");
        let jail = Jail::new(&root).expect("jail");
        let error = call(&jail, "run_shell", &json!({})).unwrap_err();
        let text = error.to_string();
        assert!(text.contains("run_shell"));
        for &name in TOOL_NAMES {
            assert!(text.contains(name), "{name} must be listed");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn every_advertised_tool_has_a_schema() {
        for &name in TOOL_NAMES {
            let schema = schema::for_tool(name).expect(name);
            assert_eq!(schema["name"], name);
            // OpenAI-compatible shape: `parameters`, not a nested `input_schema`.
            assert_eq!(schema["parameters"]["type"], "object");
            assert!(schema["parameters"]["properties"].is_object(), "{name} needs properties");
            assert!(schema["parameters"]["required"].is_array(), "{name} needs required");
            assert!(!schema["description"].as_str().unwrap_or_default().is_empty());
        }
        assert!(schema::for_tool("run_shell").is_none());
    }

    /// The catalogue is what a provider is sent, so each entry has to be the `tool` envelope a
    /// request expects — a bare schema in that array is rejected by the provider, not by us.
    #[test]
    fn the_catalogue_wraps_each_schema_in_a_function_envelope() {
        let catalogue = schema::catalogue();
        let tools = catalogue.as_array().expect("an array");
        assert_eq!(tools.len(), TOOL_NAMES.len());
        for entry in tools {
            assert_eq!(entry["type"], "function");
            assert!(entry["function"]["parameters"].is_object());
        }
    }

    #[test]
    fn tool_results_are_marked_untrusted_and_say_so_in_json() {
        let output = ToolOutput::untrusted("hello");
        let value = output.to_json();
        assert_eq!(value["untrusted"], true);
        assert_eq!(value["ok"], true);
        assert_eq!(value["text"], "hello");
    }
}
