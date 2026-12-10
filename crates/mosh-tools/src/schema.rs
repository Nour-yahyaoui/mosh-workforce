//! The JSON schema of every tool, in the shape an OpenAI-compatible provider expects.
//!
//! This is the model's view of what it can do. It is written by hand per tool rather than derived
//! from the Rust signature: a provider reads `description` and will call a tool whose arguments it
//! misunderstands, so the prose here is part of the contract, not decoration.
//!
//! `path` is always relative to the project root. The jail would refuse an absolute path anyway;
//! saying so here is what stops a model from trying it five times.

use serde_json::{json, Value};

/// The `tools` array for a chat completion request.
pub fn catalogue() -> Value {
    // `*name` rather than `name`: a closure that dereferences is not a redundant closure, so
    // clippy has nothing to suggest and the intent (&&str -> &str) is visible.
    let tools: Vec<Value> = super::TOOL_NAMES
        .iter()
        .filter_map(|name| for_tool(*name))
        .map(|function| json!({ "type": "function", "function": function }))
        .collect();
    Value::Array(tools)
}

/// One tool's schema, or `None` for a name this crate does not implement.
pub fn for_tool(name: &str) -> Option<Value> {
    let (description, properties, required) = match name {
        "list_dir" => (
            "List the entries of one directory in the project. Directories end with a slash. \
             Use \"\" or \".\" for the project root.",
            json!({
                "path": {
                    "type": "string",
                    "description": "Directory relative to the project root. Empty for the root."
                }
            }),
            json!(["path"]),
        ),
        "read_file" => (
            "Read one text file from the project. Returns the file with line numbers, so a later \
             edit can name a line. Large files are truncated in the middle and say so.",
            json!({
                "path": {
                    "type": "string",
                    "description": "File path relative to the project root."
                },
                "start_line": {
                    "type": "integer",
                    "description": "First line to return, 1-based. Omit to start at the top."
                },
                "end_line": {
                    "type": "integer",
                    "description": "Last line to return, inclusive. Omit to read to the end."
                }
            }),
            json!(["path"]),
        ),
        "search" => (
            "Search every text file under a directory for a literal string, case-insensitively. \
             Returns matching lines with their file and line number. Use this before reading \
             files one by one when looking for where something is defined.",
            json!({
                "query": {
                    "type": "string",
                    "description": "Literal text to look for. Not a regular expression."
                },
                "path": {
                    "type": "string",
                    "description": "Directory to search under, relative to the root. Empty for all."
                }
            }),
            json!(["query"]),
        ),
        _ => return None,
    };
    Some(json!({
        "name": name,
        "description": description,
        "parameters": { "type": "object", "properties": properties, "required": required },
    }))
}
