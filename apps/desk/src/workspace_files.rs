//! What is actually on disk, in one place.
//!
//! The writer learned to put a project in its own folder; the file list kept reading two levels
//! and the preview built its URL from a path the reader could not resolve. Both now ask this
//! walker, so "what exists" has one answer rather than three.
//!
//! Two layouts are read: `<chat>/<project>/<file>` for produced work, and `<chat>/<file>` for the
//! flat shape older workspaces still hold. A workspace from before the folders is not migrated —
//! moving someone's files to serve a directory convention is a worse trade than reading both.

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
}

use crate::storage::sanitize_filename;

impl crate::storage::DeskStorage {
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
