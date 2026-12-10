//! What is actually on disk, in one place.
//!
//! The writer learned to put a project in its own folder; the file list kept reading two levels
//! and the preview built its URL from a path the reader could not resolve. Both now ask this
//! walker, so "what exists" has one answer rather than three.
//!
//! Two layouts are read: `<chat>/<project>/<file>` for produced work, and `<chat>/<file>` for the
//! flat shape older workspaces still hold. A workspace from before the folders is not migrated —
//! moving someone's files to serve a directory convention is a worse trade than reading both.

use crate::storage::sanitize_filename;

impl crate::storage::DeskStorage {
    /// Every produced file, as `(chat, Some(project), file)` or `(chat, None, file)` for the older
    /// flat layout.
    ///
    /// One walker for two readers — the file list and the preview — because they must agree about
    /// what exists. When they did not, the writer learned a folder and the reader did not, and
    /// every produced file vanished from the list while the preview still served it.
    pub async fn walk_workspaces(
        &self,
    ) -> Vec<(String, Option<String>, String)> {
        let mut out = Vec::new();
        let Ok(mut chats) = tokio::fs::read_dir(self.data_dir.join("workspaces")).await else {
            return out;
        };
        while let Ok(Some(chat)) = chats.next_entry().await {
            let chat_name = chat.file_name().to_string_lossy().to_string();
            let Ok(mut entries) = tokio::fs::read_dir(chat.path()).await else {
                continue;
            };
            while let Ok(Some(entry)) = entries.next_entry().await {
                let name = entry.file_name().to_string_lossy().to_string();
                if entry.file_type().await.map(|t| t.is_file()).unwrap_or(false) {
                    // A file directly in the conversation: the layout from before projects.
                    out.push((chat_name.clone(), None, name));
                } else if let Ok(mut project) = tokio::fs::read_dir(entry.path()).await {
                    while let Ok(Some(file)) = project.next_entry().await {
                        if file.file_type().await.map(|t| t.is_file()).unwrap_or(false) {
                            out.push((
                                chat_name.clone(),
                                Some(name.clone()),
                                file.file_name().to_string_lossy().to_string(),
                            ));
                        }
                    }
                }
            }
        }
        out
    }

    /// The workspace as the panel shows it: conversations, projects, files with size and language.
    ///
    /// One walk, and every reader asks it. The tree is assembled by `file_tree::build` from these
    /// rows, so there is a single place that decides what exists and a single place that decides
    /// what it looks like.
    pub async fn workspace_tree(&self) -> crate::file_tree::WorkspaceTree {
        let mut rows = Vec::new();
        for (chat, project, file) in self.walk_workspaces().await {
            // The folder's own name, kept beside its sanitised path: `save_produced` writes into
            // the sanitised folder, and a tree that reported the raw name would disagree with the
            // read route about a folder with a space in it.
            let (project_dir, project_name) = match &project {
                Some(raw) => (Some(sanitize_filename(raw)), Some(raw.clone())),
                None => (None, None),
            };
            let path = match project_dir {
                Some(dir) => self.workspace_dir(&chat).join(dir).join(sanitize_filename(&file)),
                None => self.workspace_dir(&chat).join(sanitize_filename(&file)),
            };
            // Metadata, not the file: a 40 MB asset should not be read to show its size.
            let (size, mtime) = match tokio::fs::metadata(&path).await {
                Ok(meta) => {
                    let mtime = meta
                        .modified()
                        .ok()
                        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|since| since.as_millis() as i64)
                        .unwrap_or(0);
                    (meta.len(), mtime)
                }
                // It was there when the walk saw it; a race with a delete is not an error worth a
                // row, and a row with no size would be a file nobody can account for.
                Err(_) => continue,
            };
            rows.push((chat, project_name, file, size, mtime));
        }
        crate::file_tree::build(rows)
    }

    /// Write one file of a project into `<workspace>/<chat>/<project>/`.
    pub async fn save_published(
        &self,
        chat_id: &str,
        project: &str,
        filename: &str,
        lang: &str,
        content: &str,
        source_agent: &str,
    ) -> crate::models::ArtifactFile {
        let project = sanitize_filename(project);
        let name = sanitize_filename(filename);
        let dir = self.workspace_dir(chat_id).join(&project);
        let _ = tokio::fs::create_dir_all(&dir).await;
        let _ = tokio::fs::write(dir.join(&name), content).await;
        crate::models::ArtifactFile {
            name: format!("{}/{}/{}", sanitize_filename(chat_id), project, name),
            lang: lang.to_string(),
            size: content.len(),
            source_agent: source_agent.to_string(),
        }
    }
}
