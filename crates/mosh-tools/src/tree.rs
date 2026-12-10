//! `list_dir` — one directory, one level, no recursion.

use serde_json::Value;

use mosh_sandbox::Jail;
use mosh_types::{MoshError, MoshResult};

use crate::ToolOutput;

/// How many entries one listing returns. A directory with ten thousand files is a dependency
/// tree, and the answer to "what is in here" is not ten thousand names.
pub const ENTRY_LIMIT: usize = 400;

pub fn list_dir(jail: &Jail, arguments: &Value) -> MoshResult<ToolOutput> {
    let requested = arguments.get("path").and_then(Value::as_str).unwrap_or("");
    let path = if requested.is_empty() || requested == "." {
        jail.resolve(".")?
    } else {
        jail.resolve(requested)?
    };
    if !path.is_dir() {
        return Err(MoshError::InvalidInput(format!("{requested} is not a directory")));
    }
    let mut names: Vec<(String, bool, u64)> = Vec::new();
    let entries = std::fs::read_dir(&path)
        .map_err(|error| MoshError::Internal(format!("{}: {error}", path.display())))?;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        // A dot directory is not a secret, but `.git` alone is thousands of files and no one
        // asking "what is in this project" wants it first.
        let metadata = entry.metadata().ok();
        let is_dir = metadata.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let size = metadata.as_ref().map(|m| m.len()).unwrap_or(0);
        names.push((name, is_dir, size));
    }
    // Directories first, then files, each alphabetically: the order a person would draw it.
    names.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
    let total = names.len();
    let mut listing = String::new();
    for (name, is_dir, size) in names.iter().take(ENTRY_LIMIT) {
        if *is_dir {
            listing.push_str(&format!("{name}/\n"));
        } else {
            listing.push_str(&format!("{name}  ({})\n", human_size(*size)));
        }
    }
    let header = if requested.is_empty() || requested == "." {
        format!("./ ({total} entries)")
    } else {
        format!("{requested} ({total} entries)")
    };
    let mut truncated = false;
    if total > ENTRY_LIMIT {
        let hidden = total - ENTRY_LIMIT;
        listing.push_str(&format!("[... {hidden} more entries not shown ...]\n"));
        truncated = true;
    }
    Ok(ToolOutput {
        text: format!("{header}\n{listing}"),
        untrusted: true,
        truncated,
    })
}

fn human_size(bytes: u64) -> String {
    match bytes {
        0..=1023 => format!("{bytes} B"),
        1024..=1_048_575 => format!("{} KB", bytes / 1024),
        _ => format!("{} MB", bytes / 1_048_576),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_read_like_sizes() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(2048), "2 KB");
        assert_eq!(human_size(5 * 1_048_576), "5 MB");
    }
}
