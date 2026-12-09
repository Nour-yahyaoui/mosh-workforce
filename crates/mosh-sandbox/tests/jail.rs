//! The path jail's contract: every way a tool could leave the project root, refused.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use mosh_sandbox::Jail;
use mosh_types::MoshError;

struct TempRoot {
    path: PathBuf,
}

impl TempRoot {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("mosh-jail-{}-{id}", std::process::id()));
        std::fs::create_dir_all(&path).expect("create the temporary root");
        TempRoot { path }
    }

    fn jail(&self) -> Jail {
        Jail::new(&self.path).expect("create the jail")
    }

    fn file(&self, relative: &str, content: &str) -> PathBuf {
        let path = self.path.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create the parent directory");
        }
        std::fs::write(&path, content).expect("write the test file");
        path
    }

    fn canonical(&self, relative: &str) -> PathBuf {
        std::fs::canonicalize(self.path.join(relative)).expect("canonicalise the test path")
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn relative_paths_inside_the_root_return_the_canonical_path() {
    let root = TempRoot::new();
    root.file("src/main.rs", "fn main() {}\n");
    let jail = root.jail();
    assert_eq!(
        jail.resolve("src/main.rs").expect("nested file"),
        root.canonical("src/main.rs")
    );
    assert_eq!(jail.resolve("src").expect("directory"), root.canonical("src"));
}

#[test]
fn a_parent_directory_that_escapes_is_refused() {
    let root = TempRoot::new();
    let jail = root.jail();
    for requested in ["../../etc/passwd", "src/../../escape"] {
        assert!(
            matches!(jail.resolve(requested), Err(MoshError::Forbidden(_))),
            "resolve accepted {requested}"
        );
        assert!(
            matches!(jail.resolve_for_write(requested), Err(MoshError::Forbidden(_))),
            "resolve_for_write accepted {requested}"
        );
    }
}

#[test]
fn a_parent_directory_that_stays_inside_is_accepted() {
    let root = TempRoot::new();
    root.file("src/main.rs", "fn main() {}\n");
    let jail = root.jail();
    assert_eq!(
        jail.resolve("src/../src/main.rs").expect("inside"),
        root.canonical("src/main.rs")
    );
}

#[test]
fn absolute_paths_inside_are_accepted_and_outside_are_refused() {
    let root = TempRoot::new();
    root.file("inside.txt", "inside");
    let jail = root.jail();
    let inside = root.canonical("inside.txt");
    let requested = inside.to_str().expect("the temporary path is UTF-8");
    assert_eq!(jail.resolve(requested).expect("absolute inside"), inside);
    assert!(matches!(
        jail.resolve("/etc/passwd"),
        Err(MoshError::Forbidden(_))
    ));
}

#[cfg(unix)]
#[test]
fn a_symlink_that_points_outside_is_refused() {
    let root = TempRoot::new();
    let outside = TempRoot::new();
    let target = outside.file("secret.txt", "secret");
    let link = root.path.join("outside");
    std::os::unix::fs::symlink(&target, &link).expect("create the symlink");
    let jail = root.jail();
    assert!(matches!(
        jail.resolve("outside"),
        Err(MoshError::Forbidden(_))
    ));
    assert!(matches!(
        jail.resolve_for_write("outside/new.txt"),
        Err(MoshError::Forbidden(_))
    ));
}

#[cfg(unix)]
#[test]
fn a_symlink_that_points_inside_is_accepted() {
    let root = TempRoot::new();
    root.file("real/file.txt", "inside");
    let link = root.path.join("link");
    std::os::unix::fs::symlink(root.path.join("real"), &link).expect("create the symlink");
    let jail = root.jail();
    assert_eq!(
        jail.resolve("link/file.txt").expect("inside"),
        root.canonical("real/file.txt")
    );
    assert_eq!(
        jail.resolve_for_write("link/new.txt").expect("inside"),
        root.canonical("real").join("new.txt")
    );
}

#[cfg(unix)]
#[test]
fn a_jail_created_through_a_symlink_still_resolves_paths() {
    let real = TempRoot::new();
    real.file("src/main.rs", "fn main() {}\n");
    let holder = TempRoot::new();
    let link = holder.path.join("linkroot");
    std::os::unix::fs::symlink(&real.path, &link).expect("create the symlinked root");
    let jail = Jail::new(&link).expect("create the jail through the symlink");
    assert_eq!(
        jail.resolve("src/main.rs").expect("relative inside"),
        real.canonical("src/main.rs")
    );
    let absolute = link.join("src/main.rs");
    let requested = absolute.to_str().expect("the temporary path is UTF-8");
    assert_eq!(
        jail.resolve(requested).expect("absolute through the symlink"),
        real.canonical("src/main.rs")
    );
}

#[cfg(unix)]
#[test]
fn a_directory_symlink_out_of_the_jail_is_refused_for_writes() {
    let root = TempRoot::new();
    let outside = TempRoot::new();
    let link = root.path.join("that-dir");
    std::os::unix::fs::symlink(&outside.path, &link).expect("create the symlink");
    let jail = root.jail();
    assert!(matches!(
        jail.resolve_for_write("that-dir/new.txt"),
        Err(MoshError::Forbidden(_))
    ));
}

#[test]
fn windows_style_paths_are_refused_on_every_platform() {
    let root = TempRoot::new();
    let jail = root.jail();
    for requested in ["C:\\Windows\\", "..\\..\\x", "C:/Windows"] {
        assert!(
            matches!(jail.resolve(requested), Err(MoshError::InvalidInput(_))),
            "resolve accepted {requested}"
        );
        assert!(
            matches!(jail.resolve_for_write(requested), Err(MoshError::InvalidInput(_))),
            "resolve_for_write accepted {requested}"
        );
    }
}

#[test]
fn a_missing_path_is_judged_by_its_parent() {
    let root = TempRoot::new();
    root.file("src/existing.rs", "existing");
    let jail = root.jail();
    assert_eq!(
        jail.resolve_for_write("src/new.rs").expect("new file in an existing directory"),
        root.canonical("src").join("new.rs")
    );
    assert_eq!(
        jail.resolve_for_write("new.txt").expect("new file in the root"),
        root.canonical(".").join("new.txt")
    );
    assert!(matches!(
        jail.resolve_for_write("../new"),
        Err(MoshError::Forbidden(_))
    ));
    assert!(matches!(
        jail.resolve("src/new.rs"),
        Err(MoshError::InvalidInput(_))
    ));
}

#[test]
fn the_root_is_accepted_and_an_empty_path_is_refused() {
    let root = TempRoot::new();
    let jail = root.jail();
    assert_eq!(jail.resolve(".").expect("the root"), root.canonical("."));
    assert_eq!(
        jail.resolve_for_write(".").expect("the root"),
        root.canonical(".")
    );
    assert!(matches!(jail.resolve(""), Err(MoshError::InvalidInput(_))));
    assert!(matches!(
        jail.resolve_for_write(""),
        Err(MoshError::InvalidInput(_))
    ));
}

#[test]
fn a_file_used_as_a_directory_is_refused() {
    let root = TempRoot::new();
    root.file("Cargo.toml", "[package]\n");
    let jail = root.jail();
    assert!(matches!(
        jail.resolve("Cargo.toml/x"),
        Err(MoshError::InvalidInput(_))
    ));
    assert!(matches!(
        jail.resolve_for_write("Cargo.toml/x"),
        Err(MoshError::InvalidInput(_))
    ));
}
