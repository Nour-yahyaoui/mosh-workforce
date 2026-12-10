//! `read_file` — one text file, with line numbers and a bounded amount of it.

use serde_json::Value;

use mosh_sandbox::Jail;
use mosh_types::{MoshError, MoshResult};

use crate::ToolOutput;

/// How much of a file is returned, in bytes. A source file that matters fits; a lockfile or a
/// minified bundle does not, and pretending it did would spend the whole context window on it.
pub const READ_LIMIT: usize = 48_000;

/// A file larger than this is not text, whatever its extension says.
pub const BINARY_SNIFF: usize = 8_000;

pub fn read_file(jail: &Jail, arguments: &Value) -> MoshResult<ToolOutput> {
    let requested = arguments
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| MoshError::InvalidInput("read_file needs a path".to_string()))?;
    let path = jail.resolve(requested)?;
    let metadata = std::fs::metadata(&path)
        .map_err(|error| MoshError::NotFound(format!("{}: {error}", path.display())))?;
    if metadata.is_dir() {
        return Err(MoshError::InvalidInput(format!(
            "{} is a directory; use list_dir",
            requested
        )));
    }
    let bytes = std::fs::read(&path)
        .map_err(|error| MoshError::Internal(format!("{}: {error}", path.display())))?;
    if looks_binary(&bytes) {
        return Err(MoshError::InvalidInput(format!(
            "{requested} is not a text file ({} bytes, binary content)",
            bytes.len()
        )));
    }
    let text = String::from_utf8_lossy(&bytes);
    let start = optional_line(arguments, "start_line").unwrap_or(1).max(1);
    let end = optional_line(arguments, "end_line");

    let mut selected = String::new();
    let mut last_shown = start.saturating_sub(1);
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if number < start {
            continue;
        }
        if let Some(limit) = end {
            if number > limit {
                break;
            }
        }
        if selected.len() + line.len() + 1 > READ_LIMIT {
            let omitted = text.lines().count().saturating_sub(number - 1);
            let note = format!(
                "{selected}\n[... {omitted} more lines omitted: pass start_line/end_line to read \
                 a later range ...]"
            );
            return Ok(ToolOutput {
                text: note,
                untrusted: true,
                truncated: true,
            });
        }
        selected.push_str(&format!("{number:>5}  {line}\n"));
        last_shown = number;
    }
    if selected.is_empty() {
        // An empty range is a fact about the request, and saying which lines exist is what lets
        // the model correct itself without a second call that fails the same way.
        let total = text.lines().count();
        return Err(MoshError::InvalidInput(format!(
            "{requested} has {total} lines; lines {start}..{} select nothing",
            end.map(|e| e.to_string()).unwrap_or_else(|| "end".into())
        )));
    }
    let body = format!(
        "{requested} (lines {start}-{last_shown} of {})\n{selected}",
        text.lines().count()
    );
    Ok(ToolOutput::untrusted(&body))
}

fn optional_line(arguments: &Value, key: &str) -> Option<usize> {
    arguments.get(key).and_then(Value::as_u64).map(|value| value as usize)
}

/// A NUL byte in the first few kilobytes is the cheapest reliable signal that this is not a text
/// file. Extensions lie; content does not.
fn looks_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(BINARY_SNIFF).any(|byte| *byte == 0)
}
