//! Turning a chat answer's code into files a person can open, preview and keep.
//!
//! Until now the two halves of this project disagreed. A run wrote files into the workspace; a
//! plain chat answer left its code in the transcript, where the only way to see it run was to
//! copy it out. That is why a code block had a copy button and no "open" button — and why the
//! preview panel, which is real and works, only ever saw files a run happened to produce.
//!
//! This route closes that gap. It takes the answer a person is looking at, names each block with
//! the same rules a run uses (`artifacts::from_answer`), writes them into a folder named after
//! the request, and returns the keys. The answer keeps its position in the conversation; the
//! files are additions, never a replacement, so pressing the button twice is harmless and pressing
//! it after an edit produces the newer copy.
//!
//! Nothing here invents a path. The folder comes from `preview::folder_for`, the names come from
//! the page's own references, and every write goes through `save_published`, which sanitises.

use actix_web::{post, web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

use crate::models::ArtifactFile;
use crate::AppState;

#[derive(Deserialize)]
pub struct MaterialiseBody {
    /// The assistant turn being opened. Its text is the source, read on the server so the browser
    /// cannot ask for a folder containing arbitrary content of its choosing.
    pub message_id: u64,
    /// The request that produced it, used to name the folder (`landing-page-3f2a9c`).
    #[serde(default)]
    pub task: String,
}

/// `POST /api/desk/chats/{id}/materialise` — the code in an answer becomes workspace files.
#[post("/api/desk/chats/{id}/materialise")]
pub async fn materialise_answer(
    app: web::Data<AppState>,
    id: web::Path<String>,
    body: web::Json<MaterialiseBody>,
) -> HttpResponse {
    let chat_id = id.into_inner();
    let Some(chat) = app.storage.get_chat(&chat_id).await else {
        return HttpResponse::NotFound().json(json!({ "error": "chat not found" }));
    };
    let Some(message) = chat.messages.iter().find(|m| m.id == body.message_id) else {
        return HttpResponse::NotFound().json(json!({ "error": "message not found" }));
    };
    if message.role != "assistant" || message.text.trim().is_empty() {
        return HttpResponse::BadRequest()
            .json(json!({ "error": "only a written answer can be turned into files" }));
    }

    // The task is the person's own words when the browser has them; the chat title is a good
    // second choice and is what the folder would have been called had the run named it.
    let task = if body.task.trim().is_empty() { chat.title.clone() } else { body.task.clone() };
    // The answer is already on disk under a name derived from it; deriving the folder from the
    // message id instead would give two presses of the button two folders for one answer.
    let run_key = format!("answer-{}", body.message_id);
    let saved = crate::artifacts::save_produced(
        &app.storage,
        &chat_id,
        &message.text,
        &task,
        "mosh",
        &run_key,
    )
    .await;

    if saved.is_empty() {
        // Not an error: an answer with no runnable block is a perfectly good answer.
        return HttpResponse::Ok().json(json!({ "files": Vec::<ArtifactFile>::new() }));
    }
    let folder = crate::preview::folder_for(&task, &run_key);
    app.storage
        .record_activity(
            "files.produced",
            &chat_id,
            &format!("{} file(s) written to {}", saved.len(), folder),
        )
        .await;
    HttpResponse::Ok().json(json!({ "files": saved, "folder": folder }))
}

/// `GET /api/desk/workspace` — the tree the workspace panel draws.
#[actix_web::get("/api/desk/workspace")]
pub async fn workspace_tree(app: web::Data<AppState>) -> HttpResponse {
    let tree = app.storage.workspace_tree().await;
    HttpResponse::Ok().json(tree)
}

#[cfg(test)]
mod tests {
    use crate::file_tree::build;

    /// The route's promise, checked where it is cheap: the files it reports have keys the read
    /// route resolves, and a page and its stylesheet land in the same project.
    #[test]
    fn a_materialised_answer_reports_keys_the_reader_can_resolve() {
        let tree = build(vec![
            ("chat-7".into(), Some("landing-page-answer-1".into()), "index.html".into(), 90, 1),
            ("chat-7".into(), Some("landing-page-answer-1".into()), "styles.css".into(), 20, 2),
        ]);
        let project = &tree.chats[0].projects[0];
        assert_eq!(project.files.len(), 2, "a page and its stylesheet stay together");
        for file in &project.files {
            assert!(file.key.starts_with("workspace:chat-7/landing-page-answer-1/"), "{}", file.key);
            assert_eq!(file.key.split('/').count(), 3, "three segments, like the route expects");
        }
    }
}
