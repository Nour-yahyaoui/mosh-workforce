//! Workspace files: listing, reading, extension sniffing, and the sample document the UI
//! opens first. Split out of `main.rs` so the file routes live next to the file types.

use actix_web::{get, web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

use crate::AppState;

#[derive(Deserialize)]
#[serde(default)]
struct FileQuery {
    name: String,
}

#[get("/api/files")]
pub async fn list_files(state: web::Data<AppState>) -> HttpResponse {
    match tokio::fs::read_dir(&state.files_dir).await {
        Ok(mut rd) => {
            let mut names = Vec::new();
            while let Ok(Some(entry)) = rd.next_entry().await {
                if let Ok(ft) = entry.file_type().await {
                    if ft.is_file() {
                        names.push(entry.file_name().to_string_lossy().to_string());
                    }
                }
            }
            names.sort();
            HttpResponse::Ok().json(json!({ "files": names }))
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({ "error": e.to_string() })),
    }
}

#[get("/api/file")]
pub async fn get_file(q: web::Query<FileQuery>, state: web::Data<AppState>) -> HttpResponse {
    let name = q.name.trim();
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return HttpResponse::BadRequest().json(json!({ "error": "invalid file name" }));
    }
    let path = state.files_dir.join(name);
    let meta = match tokio::fs::metadata(&path).await {
        Ok(m) => m,
        Err(_) => return HttpResponse::NotFound().json(json!({ "error": "file not found" })),
    };

    if is_text(name) {
        match tokio::fs::read_to_string(&path).await {
            Ok(content) => HttpResponse::Ok().json(json!({ "name": name, "content": content, "size": meta.len() })),
            Err(e) => HttpResponse::InternalServerError().json(json!({ "error": e.to_string() })),
        }
    } else {
        match tokio::fs::read(&path).await {
            Ok(bytes) => HttpResponse::Ok()
                .content_type(content_type(name))
                .insert_header(("Content-Disposition", format!("inline; filename=\"{}\"", name)))
                .body(bytes),
            Err(e) => HttpResponse::InternalServerError().json(json!({ "error": e.to_string() })),
        }
    }
}
