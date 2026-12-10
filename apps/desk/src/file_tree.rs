//! The workspace as a tree, not a list of keys.
//!
//! A flat list of `workspace:<chat>/<project>/<file>` strings was enough while a run produced one
//! page. It stops being enough as soon as a person works in it: the question is not "which files
//! exist" but "what is in this project", and a list answers the first while looking like it
//! answers the second.
//!
//! So the desk serves a tree, and each file says what a person needs before opening it: how large
//! it is, and which language to highlight it as. The tree is built from the same walk the read
//! route uses, so a file cannot exist on disk and be missing here — that disagreement has caused
//! two separate bugs in this project already.

use std::collections::BTreeMap;

use serde::Serialize;

/// One produced file, as the workspace panel needs it.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct FileEntry {
    /// The name a person sees: `index.html`.
    pub name: String,
    /// The storage key the read route takes: `workspace:<chat>/<project>/<file>`.
    pub key: String,
    /// The language to highlight it as, decided here rather than guessed in the browser.
    pub lang: String,
    /// Bytes on disk, so a person can tell a real page from an empty one.
    pub size: u64,
}

/// A project folder inside a conversation: what one answer produced, kept together.
#[derive(Clone, Debug, Serialize, Default, PartialEq, Eq)]
pub struct ProjectNode {
    /// The folder name, derived from the request (`landing-page-3f2a9c`).
    pub name: String,
    pub files: Vec<FileEntry>,
    /// Newest file in the folder, so a workspace can be ordered by activity.
    pub updated_at: i64,
}

/// One conversation, with its projects and any files written before the folders existed.
#[derive(Clone, Debug, Serialize, Default, PartialEq, Eq)]
pub struct ChatNode {
    pub name: String,
    pub projects: Vec<ProjectNode>,
    /// Files directly in the conversation folder: the layout from before projects. Kept as what
    /// they are rather than folded into a fake project called "files", a name nobody chose.
    pub loose_files: Vec<FileEntry>,
    pub updated_at: i64,
}

impl ChatNode {
    /// Files in this conversation, at any depth.
    pub fn file_count(&self) -> usize {
        self.loose_files.len() + self.projects.iter().map(|p| p.files.len()).sum::<usize>()
    }
}

/// The whole workspace: every conversation that holds something.
#[derive(Clone, Debug, Serialize, Default, PartialEq, Eq)]
pub struct WorkspaceTree {
    pub chats: Vec<ChatNode>,
    /// Total files, so the panel can say a number without walking the tree again.
    pub file_count: usize,
}

/// The language a file should be highlighted as.
///
/// Deliberately small and explicit: an unknown extension is `text`, never a guess, because a guess
/// is how a `.md` ends up coloured as Rust.
pub fn language_of(name: &str) -> String {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "html",
        "css" => "css",
        "js" | "mjs" | "cjs" => "javascript",
        "ts" | "tsx" => "typescript",
        "jsx" => "jsx",
        "json" => "json",
        "rs" => "rust",
        "py" => "python",
        "sh" | "bash" => "bash",
        "sql" => "sql",
        "md" | "markdown" => "markdown",
        "toml" => "toml",
        "yml" | "yaml" => "yaml",
        "svg" => "svg",
        _ => "text",
    }
    .to_string()
}

/// Assemble the tree from flat `(chat, project, file, size, mtime)` rows.
///
/// Pure, so the shape can be tested without a disk: the walking lives in `workspace_files.rs`, and
/// this is the part that decides what the panel sees.
pub fn build(rows: Vec<(String, Option<String>, String, u64, i64)>) -> WorkspaceTree {
    // Ordered maps keep the output stable between runs, which matters when two panels are being
    // compared by hand and when a screenshot is being diffed.
    let mut chats: BTreeMap<String, ChatNode> = BTreeMap::new();
    let mut times: BTreeMap<(String, String), i64> = BTreeMap::new();

    for (chat, project, file, size, mtime) in rows {
        let entry = FileEntry { name: file, key: String::new(), lang: String::new(), size };
        let node = chats.entry(chat.clone()).or_default();
        node.name = chat.clone();
        node.updated_at = node.updated_at.max(mtime);
        match project {
            Some(project) => {
                let slot = times.entry((chat.clone(), project.clone())).or_insert(mtime);
                *slot = (*slot).max(mtime);
                if !node.projects.iter().any(|p| p.name == project) {
                    node.projects.push(ProjectNode { name: project.clone(), ..Default::default() });
                }
                let folder = node.projects.iter_mut().find(|p| p.name == project);
                if let Some(folder) = folder {
                    folder.files.push(FileEntry {
                        key: format!("workspace:{chat}/{project}/{}", entry.name),
                        lang: language_of(&entry.name),
                        ..entry
                    });
                }
            }
            None => node.loose_files.push(FileEntry {
                key: format!("workspace:{chat}/{}", entry.name),
                lang: language_of(&entry.name),
                ..entry
            }),
        }
    }

    let mut out = Vec::with_capacity(chats.len());
    let mut file_count = 0;
    for (chat, mut node) in chats {
        node.loose_files.sort_by(|a, b| a.name.cmp(&b.name));
        node.projects.sort_by(|a, b| a.name.cmp(&b.name));
        for project in &mut node.projects {
            project.files.sort_by(|a, b| a.name.cmp(&b.name));
            project.updated_at = times
                .get(&(chat.clone(), project.name.clone()))
                .copied()
                .unwrap_or(node.updated_at);
        }
        // A project that was finished last sorts before one that was not.
        node.updated_at = node.projects.iter().map(|p| p.updated_at).fold(node.updated_at, i64::max);
        file_count += node.file_count();
        if node.file_count() > 0 {
            out.push(node);
        }
    }
    out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| a.name.cmp(&b.name)));
    WorkspaceTree { chats: out, file_count }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Row = (String, Option<String>, String, u64, i64);

    fn row(chat: &str, project: Option<&str>, file: &str, size: u64, mtime: i64) -> Row {
        (chat.into(), project.map(str::to_string), file.into(), size, mtime)
    }

    #[test]
    fn a_project_holds_its_files_and_each_key_reads_back() {
        let tree = build(vec![
            row("chat-1", Some("landing-3f2a9c"), "index.html", 120, 10),
            row("chat-1", Some("landing-3f2a9c"), "styles.css", 40, 12),
        ]);
        assert_eq!(tree.file_count, 2);
        let chat = &tree.chats[0];
        assert_eq!(chat.name, "chat-1");
        let project = &chat.projects[0];
        assert_eq!(project.name, "landing-3f2a9c");
        assert_eq!(project.files.len(), 2);
        let page = &project.files[0];
        assert_eq!(page.name, "index.html");
        assert_eq!(page.lang, "html");
        assert_eq!(page.key, "workspace:chat-1/landing-3f2a9c/index.html");
        assert_eq!(page.size, 120);
        assert_eq!(project.files[1].lang, "css");
    }

    #[test]
    fn the_older_flat_layout_is_loose_files_not_a_fake_project() {
        // A file from before the project folders is still a file. Its key matches the two-segment
        // route that serves it, and it is shown where it actually is.
        let tree = build(vec![row("chat-9", None, "pricing.html", 10, 1)]);
        let chat = &tree.chats[0];
        assert!(chat.projects.is_empty());
        assert_eq!(chat.loose_files[0].key, "workspace:chat-9/pricing.html");
        assert_eq!(tree.file_count, 1);
    }

    #[test]
    fn an_empty_workspace_is_empty() {
        let tree = build(Vec::new());
        assert!(tree.chats.is_empty());
        assert_eq!(tree.file_count, 0);
    }

    #[test]
    fn the_most_recently_touched_workspace_comes_first() {
        let tree = build(vec![
            row("old", Some("p"), "a.html", 1, 5),
            row("new", Some("p"), "b.html", 1, 900),
        ]);
        assert_eq!(tree.chats[0].name, "new");
        assert_eq!(tree.chats[1].name, "old");
    }

    #[test]
    fn the_older_project_is_ordered_by_its_newest_file() {
        let tree = build(vec![
            row("c", Some("a-project"), "x.html", 1, 5),
            row("c", Some("b-project"), "y.html", 1, 800),
        ]);
        let chat = &tree.chats[0];
        assert_eq!(chat.projects[1].name, "b-project");
        assert_eq!(chat.projects[1].updated_at, 800);
        assert_eq!(chat.updated_at, 800);
    }

    #[test]
    fn a_language_is_an_explicit_choice_and_never_a_guess() {
        assert_eq!(language_of("index.html"), "html");
        assert_eq!(language_of("STYLES.CSS"), "css");
        assert_eq!(language_of("app.mjs"), "javascript");
        assert_eq!(language_of("README.md"), "markdown");
        assert_eq!(language_of("no-extension"), "text");
        assert_eq!(language_of("data.bin"), "text", "an unknown extension is text, not a guess");
    }
}
