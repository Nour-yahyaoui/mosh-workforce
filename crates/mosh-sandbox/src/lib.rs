//! mosh-sandbox — Path jail, command runner and resource limits.
//!
//! Owns the safety boundary: canonicalising every path and rejecting anything that escapes
//! the project root (`..`, symlinks, absolute paths, Windows prefixes), the command runner
//! with timeouts and output caps, the child-process environment whitelist, and the cloud-mode
//! container limits.
//!
//! Both cloud and local modes go through here, so a tool cannot bypass the jail.
//!
//! The path jail is implemented and is what `mosh-tools` resolves every path through. The command
//! runner and resource limits are still to come; they belong here for the same reason, so that no
//! tool can reach a process without passing the same boundary.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

use mosh_types::{MoshError, MoshResult};

/// The project-root jail. Every path a tool touches is resolved through this first.
pub struct Jail {
    root: PathBuf,
}

impl Jail {
    /// Create a jail rooted at `root`. The root must already exist and be a directory.
    pub fn new(root: impl Into<PathBuf>) -> Result<Jail, MoshError> {
        let root = root.into();
        let metadata = std::fs::metadata(&root).map_err(|error| {
            MoshError::InvalidInput(format!("jail root is unavailable: {error}"))
        })?;
        if !metadata.is_dir() {
            return Err(MoshError::InvalidInput("jail root is not a directory".to_string()));
        }
        let root = std::fs::canonicalize(&root).map_err(|error| {
            MoshError::InvalidInput(format!("jail root is unavailable: {error}"))
        })?;
        Ok(Jail { root })
    }

    /// Resolve a path that already exists, following symlinks, and refuse any escape.
    pub fn resolve(&self, requested: &str) -> MoshResult<PathBuf> {
        let candidate = self.lexical(requested)?;
        let canonical = std::fs::canonicalize(&candidate)
            .map_err(|error| MoshError::InvalidInput(format!("path is unavailable: {error}")))?;
        self.contains(&canonical)?;
        Ok(canonical)
    }

    /// Resolve a path that may not exist yet. The nearest existing ancestor must be a
    /// directory inside the jail; the missing tail is appended without following it.
    pub fn resolve_for_write(&self, requested: &str) -> MoshResult<PathBuf> {
        let candidate = self.lexical(requested)?;
        let (existing, missing) = nearest_existing(&candidate)?;
        let canonical = std::fs::canonicalize(&existing)
            .map_err(|error| MoshError::InvalidInput(format!("path is unavailable: {error}")))?;
        self.contains(&canonical)?;
        if !missing.is_empty() && !canonical.is_dir() {
            return Err(MoshError::InvalidInput(format!(
                "{} is not a directory",
                canonical.display()
            )));
        }
        let mut resolved = canonical;
        for part in missing {
            resolved.push(part);
        }
        self.contains(&resolved)?;
        Ok(resolved)
    }

    /// Build the path lexically under the root. This catches `..` escapes and Windows
    /// syntax before any filesystem lookup, so a missing file cannot hide an escape.
    /// Containment is deliberately checked later, on the canonical result: a lexical
    /// candidate may still contain a symlink or an aliased root path (macOS `/tmp` is a
    /// symlink to `/private/tmp`), and refusing the alias would break a real machine.
    fn lexical(&self, requested: &str) -> MoshResult<PathBuf> {
        if requested.is_empty() {
            return Err(MoshError::InvalidInput("path is empty".to_string()));
        }
        if requested.contains('\0') {
            return Err(MoshError::InvalidInput("path contains a NUL byte".to_string()));
        }
        if requested.contains('\\') || has_windows_prefix(requested) {
            return Err(MoshError::InvalidInput(format!(
                "Windows-style paths are not allowed: {requested}"
            )));
        }

        let path = Path::new(requested);
        let absolute = path.is_absolute();
        let mut candidate = if absolute { PathBuf::new() } else { self.root.clone() };
        // Depth below the root for a relative path. A `..` at depth zero leaves the jail
        // even when the resulting path does not exist yet, so it must be refused here
        // rather than reported later as an unavailable path.
        let mut depth: usize = 0;
        for component in path.components() {
            match component {
                Component::CurDir => {}
                Component::Normal(part) => {
                    candidate.push(part);
                    depth += 1;
                }
                Component::ParentDir => {
                    let escaped = if absolute { !candidate.pop() } else { depth == 0 };
                    if escaped {
                        return Err(MoshError::Forbidden(format!(
                            "path escapes the jail: {requested}"
                        )));
                    }
                    if !absolute {
                        candidate.pop();
                        depth -= 1;
                    }
                }
                Component::RootDir => {
                    if !absolute {
                        return Err(MoshError::Forbidden(format!(
                            "path escapes the jail: {requested}"
                        )));
                    }
                    candidate.push("/");
                }
                Component::Prefix(prefix) => {
                    return Err(MoshError::InvalidInput(format!(
                        "Windows-style paths are not allowed: {}",
                        prefix.as_os_str().to_string_lossy()
                    )));
                }
            }
        }
        Ok(candidate)
    }

    /// Refuse anything that is not the root itself or below it.
    fn contains(&self, path: &Path) -> MoshResult<()> {
        if path.starts_with(&self.root) {
            Ok(())
        } else {
            Err(MoshError::Forbidden(format!("path escapes the jail: {}", path.display())))
        }
    }
}

/// `C:` prefixes are Windows drive syntax even when the separator is a forward slash.
fn has_windows_prefix(requested: &str) -> bool {
    let bytes = requested.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Split a path into its nearest existing ancestor and the missing tail. The ancestor is
/// inspected with `symlink_metadata` so a symlink is canonicalised (and therefore checked)
/// rather than silently treated as a missing directory.
fn nearest_existing(path: &Path) -> MoshResult<(PathBuf, Vec<OsString>)> {
    let mut current = path.to_path_buf();
    let mut missing = Vec::new();
    loop {
        if std::fs::symlink_metadata(&current).is_ok() {
            return Ok((current, missing));
        }
        let name = current.file_name().ok_or_else(|| {
            MoshError::InvalidInput(format!("path has no parent: {}", path.display()))
        })?;
        let parent = current.parent().ok_or_else(|| {
            MoshError::InvalidInput(format!("path has no parent: {}", path.display()))
        })?;
        missing.insert(0, name.to_os_string());
        current = parent.to_path_buf();
    }
}
