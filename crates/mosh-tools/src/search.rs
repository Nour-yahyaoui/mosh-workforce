//! `search` — a literal, case-insensitive grep over the project, bounded and skippable.

use serde_json::Value;

use mosh_sandbox::Jail;
use mosh_types::{MoshError, MoshResult};

use crate::ToolOutput;

/// Matches returned. Enough to find a symbol's definition and its uses; not enough to paste a
/// file back through the context window.
pub const MATCH_LIMIT: usize = 200;

/// Files visited before the walk gives up. A vendored dependency tree can be enormous, and a
/// search that takes a minute is a search the model has already started reasoning past.
pub const FILE_LIMIT: usize = 4_000;

/// Directories never worth descending into: build output and dependency caches are generated,
/// and `.git` is not source.
const SKIP: &[&str] = &[
    ".git", "node_modules", "target", "dist", "build", ".next", ".venv", "__pycache__", "vendor",
];

pub fn search(jail: &Jail, arguments: &Value) -> MoshResult<ToolOutput> {
    let query = arguments
        .get("query")
        .and_then(Value::as_str)
        .ok_or_else(|| MoshError::InvalidInput("search needs a query".to_string()))?;
    if query.trim().is_empty() {
        return Err(MoshError::InvalidInput("search query is empty".to_string()));
    }
    let requested = arguments.get("path").and_then(Value::as_str).unwrap_or("");
    let root = if requested.is_empty() || requested == "." {
        jail.resolve(".")?
    } else {
        jail.resolve(requested)?
    };
    if !root.is_dir() {
        return Err(MoshError::InvalidInput(format!("{requested} is not a directory")));
    }
    let needle = query.to_lowercase();
    let mut matches: Vec<String> = Vec::new();
    let mut visited = 0usize;
    let mut capped = false;
    walk(&root, &root, &needle, &mut matches, &mut visited, &mut capped);
    let truncated = capped || matches.len() >= MATCH_LIMIT;
    if matches.is_empty() {
        let text = format!("No match for {query:?} in {}\n", display(&root));
        return Ok(ToolOutput {
            text,
            untrusted: true,
            truncated,
        });
    }
    let shown: Vec<String> = matches.iter().take(MATCH_LIMIT).cloned().collect();
    let mut text = format!("{} matches for {:?}:\n{}", matches.len(), query, shown.join("\n"));
    if matches.len() > MATCH_LIMIT {
        let more = matches.len() - MATCH_LIMIT;
        text.push_str(&format!("\n[... {more} more matches not shown ...]"));
    }
    Ok(ToolOutput { text, untrusted: true, truncated })
}

fn walk(
    dir: &std::path::Path,
    base: &std::path::Path,
    needle: &str,
    matches: &mut Vec<String>,
    visited: &mut usize,
    capped: &mut bool,
) {
    if *capped || matches.len() >= MATCH_LIMIT {
        return;
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        if *visited >= FILE_LIMIT {
            *capped = true;
            return;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            if SKIP.contains(&name.as_str()) || name.starts_with('.') {
                continue;
            }
            walk(&entry.path(), base, needle, matches, visited, capped);
            continue;
        }
        *visited += 1;
        let path = entry.path();
        // A huge file is skipped rather than read: a match inside a 40MB log is not what the
        // model asked for, and reading it costs more than the answer is worth.
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        if size > 1_048_576 {
            continue;
        }
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(_) => continue,
        };
        if bytes.iter().take(2_000).any(|b| *b == 0) {
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        let relative = path.strip_prefix(base).unwrap_or(&path).display().to_string();
        for (index, line) in text.lines().enumerate() {
            if matches.len() >= MATCH_LIMIT {
                return;
            }
            if line.to_lowercase().contains(needle) {
                let trimmed = line.trim();
                matches.push(format!("{relative}:{}: {}", index + 1, clip(trimmed, 160)));
            }
        }
    }
}

fn clip(line: &str, width: usize) -> String {
    if line.chars().count() <= width {
        return line.to_string();
    }
    let kept: String = line.chars().take(width).collect();
    format!("{kept}...")
}

fn display(path: &std::path::Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| ".".into())
}
