//! Saving the files a run produced.
//!
//! Naming lives in [`crate::artifact_files`]; this is only the step that writes those names to the
//! desk's storage. The two are separate because naming is pure and testable while saving is I/O
//! and a folder decision, and because a file name that never reaches the disk is a promise the
//! surface cannot keep: the folder is chosen once per answer, not once per file.

use crate::artifact_files::from_answer;

/// Write the files one answer produced, and return what was written.
pub async fn save_produced(
    storage: &crate::storage::DeskStorage,
    chat_id: &str,
    answer: &str,
    task: &str,
    agent_id: &str,
    run_id: &str,
) -> Vec<crate::models::ArtifactFile> {
    // One answer, one folder. Without it, two answers that both produce `index.html` are the same
    // file: the second silently replaced the first and the preview showed whichever arrived last.
    let folder = crate::preview::folder_for(task, run_id);
    let mut saved = Vec::with_capacity(3);
    for file in from_answer(answer, task, agent_id) {
        saved.push(
            storage
                .save_published(chat_id, &folder, &file.name, &file.lang, &file.content, agent_id)
                .await,
        );
    }
    saved
}
