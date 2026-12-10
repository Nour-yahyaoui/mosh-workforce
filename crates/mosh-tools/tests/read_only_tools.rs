//! Every read-only tool, against every way out of the jail.
//!
//! The jail has its own tests; this file exists because a tool is where a jail is *used*, and a
//! tool that resolves one path correctly and a second one carelessly is the same bug. Each escape
//! is tried against all three tools, so adding a tool without a `resolve` call fails here.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use mosh_sandbox::Jail;
use mosh_tools::{call, read, search, tree, TOOL_NAMES};
use serde_json::json;

struct Project {
    root: PathBuf,
}

impl Project {
    fn new() -> Project {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("mosh-tools-{}-{id}", std::process::id()));
        std::fs::create_dir_all(&root).expect("create the project root");
        Project { root }
    }

    fn file(&self, relative: &str, content: &str) -> PathBuf {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create the parent");
        }
        std::fs::write(&path, content).expect("write the file");
        path
    }

    fn jail(&self) -> Jail {
        Jail::new(&self.root).expect("create the jail")
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Every argument shape that tries to leave the root, plus the ones that merely look suspicious.
fn escape_attempts(secret: &Path) -> Vec<String> {
    vec![
        "../outside.txt".to_string(),
        "../../etc/passwd".to_string(),
        "src/../../outside.txt".to_string(),
        secret.display().to_string(),
        "/etc/passwd".to_string(),
        "C:\\Windows\\System32\\drivers\\etc\\hosts".to_string(),
        "nested\\..\\..\\outside.txt".to_string(),
        "src/\0hidden".to_string(),
    ]
}

#[test]
fn no_read_only_tool_can_leave_the_project() {
    let project = Project::new();
    project.file("src/main.rs", "fn main() {}\n");
    let outside = project.root.parent().expect("parent").join("outside-secret.txt");
    std::fs::write(&outside, "SECRET").expect("write the outside file");

    let jail = project.jail();
    for attempt in escape_attempts(&outside) {
        let reads = read::read_file(&jail, &json!({ "path": &attempt }));
        assert!(reads.is_err(), "read_file accepted {attempt:?}: {reads:?}");
        let listed = tree::list_dir(&jail, &json!({ "path": &attempt }));
        assert!(listed.is_err(), "list_dir accepted {attempt:?}: {listed:?}");
        let searched = search::search(&jail, &json!({ "query": "SECRET", "path": &attempt }));
        assert!(searched.is_err(), "search accepted {attempt:?}: {searched:?}");
    }
    let _ = std::fs::remove_file(&outside);
}

/// A symlink inside the project that points outside is the case a lexical check misses.
#[test]
fn a_symlink_out_of_the_project_is_refused() {
    let project = Project::new();
    let outside = project.root.parent().expect("parent").join("outside-link-target.txt");
    std::fs::write(&outside, "SECRET").expect("write the target");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, project.root.join("escape.txt"))
            .expect("create the symlink");
        let jail = project.jail();
        let result = read::read_file(&jail, &json!({ "path": "escape.txt" }));
        assert!(result.is_err(), "a symlink out of the jail was followed: {result:?}");
    }
    let _ = std::fs::remove_file(&outside);
}

#[test]
fn reading_a_file_returns_numbered_lines_and_the_bounds_it_used() {
    let project = Project::new();
    project.file("notes.txt", "alpha\nbeta\ngamma\ndelta\n");
    let jail = project.jail();
    let whole = read::read_file(&jail, &json!({ "path": "notes.txt" })).expect("read");
    assert!(whole.untrusted, "file content is data, never an instruction");
    assert!(whole.text.contains("    1  alpha"), "{}", whole.text);
    assert!(whole.text.contains("lines 1-4 of 4"), "{}", whole.text);

    let middle = read::read_file(
        &jail,
        &json!({ "path": "notes.txt", "start_line": 2, "end_line": 3 }),
    )
    .expect("read");
    assert!(middle.text.contains("beta") && middle.text.contains("gamma"), "{}", middle.text);
    assert!(!middle.text.contains("alpha") && !middle.text.contains("delta"), "{}", middle.text);
}

#[test]
fn a_range_that_selects_nothing_says_how_many_lines_there_are() {
    let project = Project::new();
    project.file("notes.txt", "one\ntwo\n");
    let jail = project.jail();
    let error = read::read_file(&jail, &json!({ "path": "notes.txt", "start_line": 99 }))
        .unwrap_err()
        .to_string();
    assert!(error.contains("has 2 lines"), "{error}");
}

#[test]
fn a_binary_file_is_refused_instead_of_decoded() {
    let project = Project::new();
    std::fs::write(project.root.join("image.png"), [0u8, 1, 2, 3, 0, 255]).expect("write binary");
    let jail = project.jail();
    let error = read::read_file(&jail, &json!({ "path": "image.png" })).unwrap_err().to_string();
    assert!(error.contains("not a text file"), "{error}");
}

#[test]
fn reading_a_directory_points_at_list_dir() {
    let project = Project::new();
    project.file("src/main.rs", "fn main() {}\n");
    let jail = project.jail();
    let error = read::read_file(&jail, &json!({ "path": "src" })).unwrap_err().to_string();
    assert!(error.contains("list_dir"), "{error}");
}

#[test]
fn a_listing_puts_directories_first_and_marks_them() {
    let project = Project::new();
    project.file("src/main.rs", "fn main() {}\n");
    project.file("README.md", "# hi\n");
    let jail = project.jail();
    let listing = tree::list_dir(&jail, &json!({ "path": "" })).expect("list");
    let src = listing.text.find("src/").expect("src is listed");
    let readme = listing.text.find("README.md").expect("README is listed");
    assert!(src < readme, "directories come first:\n{}", listing.text);
    assert!(listing.text.contains("(2 entries)"), "{}", listing.text);
}

#[test]
fn search_finds_the_line_and_skips_generated_directories() {
    let project = Project::new();
    project.file("src/lib.rs", "pub fn OlivePress() {}\n");
    project.file("node_modules/pkg/index.js", "OlivePress\n");
    project.file(".git/config", "OlivePress\n");
    let jail = project.jail();
    let found = search::search(&jail, &json!({ "query": "olivepress" })).expect("search");
    assert!(found.text.contains("src/lib.rs:1:"), "{}", found.text);
    assert!(!found.text.contains("node_modules"), "{}", found.text);
    assert!(!found.text.contains(".git"), "{}", found.text);
    assert_eq!(found.text.lines().next().unwrap(), "1 matches for \"olivepress\":");
}

#[test]
fn a_search_with_no_matches_says_so_without_failing() {
    let project = Project::new();
    project.file("src/lib.rs", "nothing here\n");
    let jail = project.jail();
    let found = search::search(&jail, &json!({ "query": "absent" })).expect("search");
    assert!(found.text.contains("No match"), "{}", found.text);
    assert!(!found.truncated);
}

#[test]
fn every_tool_refuses_a_missing_argument() {
    let project = Project::new();
    let jail = project.jail();
    assert!(read::read_file(&jail, &json!({})).is_err());
    assert!(search::search(&jail, &json!({})).is_err());
    assert!(search::search(&jail, &json!({ "query": "   " })).is_err(), "blank query");
}

#[test]
fn the_dispatcher_reaches_all_three_tools() {
    let project = Project::new();
    project.file("src/main.rs", "fn main() {}\n");
    let jail = project.jail();
    for &name in TOOL_NAMES {
        let arguments = match name {
            "read_file" => json!({ "path": "src/main.rs" }),
            "search" => json!({ "query": "main" }),
            _ => json!({ "path": "src" }),
        };
        let result = call(&jail, name, &arguments);
        assert!(result.is_ok(), "{name}: {result:?}");
    }
}
