//! Managed project roots, separate from generated chat artifacts. No shell or file tools.
use std::{io, path::{Path, PathBuf}};
use actix_web::{get, post, web, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::{fs, io::AsyncWriteExt};
use uuid::Uuid;
use crate::{storage::DeskStorage, AppState};

#[derive(Debug, Serialize)]
struct Project { id: String, root: PathBuf }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Consent { approved: bool }

async fn directory(path: &Path, create: bool) -> io::Result<()> {
    if create {
        match fs::create_dir(path).await {
            Ok(()) => {},
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {},
            Err(e) => return Err(e),
        }
    }
    let meta = fs::symlink_metadata(path).await?;
    if !meta.is_dir() || meta.file_type().is_symlink() || fs::canonicalize(path).await?.as_path() != path {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "Unsafe project directory"));
    }
    Ok(())
}

async fn root(storage: &DeskStorage, id: &str, create: bool) -> io::Result<PathBuf> {
    if Uuid::parse_str(id).map(|uuid| uuid.to_string()).ok().as_deref() != Some(id) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Invalid project identity"));
    }
    let parent = fs::canonicalize(&storage.data_dir).await?.join("projects");
    directory(&parent, create).await?;
    let path = parent.join(id);
    directory(&path, create).await?;
    Ok(path)
}

async fn lookup(storage: &DeskStorage, chat_id: &str, create: bool) -> io::Result<Option<Project>> {
    // Serialize creation with chat deletion and other state writes. Only IDs, not
    // caller-supplied paths, are persisted. Existing chats deserialize unchanged.
    let mut state = storage.state.lock().await;
    let index = state.chats.iter().position(|c| c.id == chat_id)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Chat not found"))?;
    if let Some(id) = &state.chats[index].workspace_id {
        return Ok(Some(Project { id: id.clone(), root: root(storage, id, false).await? }));
    }
    if !create { return Ok(None); }
    let id = Uuid::new_v4().to_string();
    let path = root(storage, &id, true).await?;
    let mut updated = state.clone();
    updated.chats[index].workspace_id = Some(id.clone());
    let bytes = serde_json::to_vec_pretty(&updated).map_err(io::Error::other)?;
    let temp = storage.data_dir.join(format!(".project-{}.tmp", Uuid::new_v4()));
    let result = async {
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&temp).await?;
        file.write_all(&bytes).await?;
        file.sync_all().await?;
        drop(file);
        fs::rename(&temp, storage.data_dir.join("state.json")).await
    }.await;
    if result.is_err() { let _ = fs::remove_file(&temp).await; }
    result?;
    *state = updated;
    Ok(Some(Project { id, root: path }))
}

async fn respond(app: &AppState, chat: &str, create: bool) -> HttpResponse {
    if app.hosted {
        return HttpResponse::Forbidden().json(json!({"error":"Project workspaces are local-desk only for now"}));
    }
    match lookup(&app.storage, chat, create).await {
        Ok(project) => HttpResponse::Ok().json(json!({"workspace":project})),
        Err(e) => {
            let status = match e.kind() {
                io::ErrorKind::NotFound => actix_web::http::StatusCode::NOT_FOUND,
                io::ErrorKind::PermissionDenied => actix_web::http::StatusCode::FORBIDDEN,
                _ => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            };
            HttpResponse::build(status).json(json!({"error":"Workspace unavailable. Check the selected chat, storage permissions and project directory. Nothing was executed."}))
        }
    }
}
#[get("/api/desk/chats/{id}/workspace")]
async fn inspect(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    respond(&app, &id, false).await
}
#[post("/api/desk/chats/{id}/workspace")]
async fn create_project(app: web::Data<AppState>, id: web::Path<String>, body: web::Json<Consent>) -> HttpResponse {
    if !body.approved { return HttpResponse::Forbidden().json(json!({"error":"Explicit folder creation approval required"})); }
    respond(&app, &id, true).await
}
pub fn routes(config: &mut web::ServiceConfig) { config.service(inspect).service(create_project); }

#[cfg(test)]
mod tests {
    use super::*;
    async fn storage(path: &Path) -> DeskStorage {
        DeskStorage::init(path.to_owned(), path.join("agents"), path.join("registry")).await.unwrap()
    }
    #[tokio::test]
    async fn projects_are_explicit_durable_scoped_and_fail_closed() {
        let temp = std::env::temp_dir().join(format!("project-test-{}", Uuid::new_v4()));
        let a = storage(&temp.join("a")).await;
        let b = storage(&temp.join("b")).await;
        let chat = a.create_chat(String::new(), "Project").await;
        assert!(lookup(&a, &chat.id, false).await.unwrap().is_none());
        assert!(!a.data_dir.join("projects").exists());
        assert!(lookup(&b, &chat.id, true).await.is_err());
        let first = lookup(&a, &chat.id, true).await.unwrap().unwrap();
        let again = lookup(&a, &chat.id, true).await.unwrap().unwrap();
        assert_eq!(first.id, again.id);
        assert_eq!(first.root, again.root);
        assert!(first.root.starts_with(fs::canonicalize(&a.data_dir).await.unwrap()));
        let reopened = storage(&a.data_dir).await;
        assert_eq!(lookup(&reopened, &chat.id, false).await.unwrap().unwrap().id, first.id);
        for id in ["../escape", "/tmp/escape", "C:\\escape", "not-a-uuid"] {
            assert!(root(&a, id, true).await.is_err());
        }
        fs::remove_dir(&first.root).await.unwrap();
        assert!(lookup(&a, &chat.id, true).await.is_err(), "Missing bound roots are never silently recreated");
        let fresh = a.create_chat(String::new(), "Write failure").await;
        fs::remove_file(a.data_dir.join("state.json")).await.unwrap();
        fs::create_dir(a.data_dir.join("state.json")).await.unwrap();
        assert!(lookup(&a, &fresh.id, true).await.is_err());
        assert!(a.get_chat(&fresh.id).await.unwrap().workspace_id.is_none());
        fs::remove_dir_all(temp).await.unwrap();
    }
    #[cfg(unix)]
    #[tokio::test]
    async fn symlinked_roots_and_parents_are_rejected() {
        let temp = std::env::temp_dir().join(format!("project-links-{}", Uuid::new_v4()));
        let store = storage(&temp).await;
        let outside = temp.join("outside"); fs::create_dir(&outside).await.unwrap();
        std::os::unix::fs::symlink(&outside, temp.join("projects")).unwrap();
        assert!(root(&store, &Uuid::new_v4().to_string(), true).await.is_err());
        assert!(fs::read_dir(&outside).await.unwrap().next_entry().await.unwrap().is_none());
        fs::remove_file(temp.join("projects")).await.unwrap();
        fs::create_dir(temp.join("projects")).await.unwrap();
        let id = Uuid::new_v4().to_string();
        std::os::unix::fs::symlink(&outside, temp.join("projects").join(&id)).unwrap();
        assert!(root(&store, &id, false).await.is_err());
        fs::remove_dir_all(temp).await.unwrap();
    }
}
