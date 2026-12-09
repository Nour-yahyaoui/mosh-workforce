//! Where the desk keeps its files.
//!
//! Everything is resolved from the repository root, never from the process's working
//! directory, so starting the binary from anywhere behaves the same way. Each location
//! can be overridden by an environment variable for a hosted deployment.

use std::path::PathBuf;

/// `(data_dir, agents_dir, registry_dir)`.
pub fn resolve() -> (PathBuf, PathBuf, PathBuf) {
    // Resolve relative to the repository root (this crate lives at `<root>/apps/desk`),
    // never to whatever directory the process happened to be started from.
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|app_dir| app_dir.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let data_dir = std::env::var("MOSH_DESK_DATA_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root.join(".mosh-desk"));

    let agents_dir = std::env::var("MOSH_AGENTS_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root.join("agents"));

    let registry_dir = std::env::var("MOSH_REGISTRY_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root.join("registry"));

    (data_dir, agents_dir, registry_dir)
}
