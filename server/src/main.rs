//! Pompei — Leader Brain. A raw Actix-web server.
//!
//! - `POST /api/chat`  : streaming chat. Rotates through five Groq API keys,
//!   streams the reply back word-by-word over SSE. History is kept in memory
//!   and persisted to NeonDB.
//! - `GET /api/file`   : returns a file. Text files are streamed to the UI,
//!   highlighted and animated word by word; binary files are downloaded.
//! - `GET /`           : the glassmorphism UI (embedded in ui.rs).

mod brain;
mod db;
mod ui;

use std::path::PathBuf;

use actix_web::middleware::Logger;
use actix_web::web::Bytes;
use actix_web::{get, post, web, App, HttpResponse, HttpServer};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::json;
use tower_http::cors::Cors;

pub struct AppState {
    pub pool: brain::KeyPool,
    pub model: String,
    pub groq_url: String,
    pub db: db::Db,
    pub history: tokio::sync::Mutex<Vec<brain::ChatMsg>>,
    pub files_dir: PathBuf,
}

#[derive(Deserialize)]
struct ChatRequest {
    message: String,
}

#[derive(Deserialize)]
struct FileQuery {
    name: String,
}

#[get("/")]
async fn index() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(ui::INDEX)
}

#[get("/api/health")]
async fn health() -> HttpResponse {
    HttpResponse::Ok().json(json!({ "status": "ok" }))
}

#[get("/api/status")]
async fn status(state: web::Data<AppState>) -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "name": "pompei-brain",
        "model": state.model,
        "groq_url": state.groq_url,
        "keys": state.pool.len(),
        "db": state.db.enabled(),
    }))
}

#[post("/api/chat")]
async fn chat(body: web::Json<ChatRequest>, state: web::Data<AppState>) -> HttpResponse {
    let user_msg = body.message.trim().to_string();
    if user_msg.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty message" }));
    }

    // Build context from recent history, record the user turn.
    let mut messages = Vec::new();
    {
        let mut hist = state.history.lock().await;
        messages.extend(hist.iter().skip(hist.len().saturating_sub(20)).cloned());
        hist.push(brain::ChatMsg {
            role: "user".into(),
            content: user_msg.clone(),
        });
        if hist.len() > 40 {
            hist.drain(0..hist.len() - 40);
        }
    }
    messages.push(brain::ChatMsg {
        role: "user".into(),
        content: user_msg.clone(),
    });
    state.db.save("user", &user_msg).await;

    // Open a Groq stream (rotating keys on failure).
    let resp = match brain::open_stream(&state, &messages).await {
        Ok(r) => r,
        Err(e) => {
            log::error!("chat: open_stream failed: {}", e);
            return sse_error(&e);
        }
    };

    let words = brain::word_stream(resp).await;
    let st = state.clone();
    let s = async_stream::stream! {
        let mut words = words;
        let mut full = String::new();
        while let Some(word) = words.next().await {
            full.push_str(&word);
            let ev = json!({ "type": "word", "word": word }).to_string();
            yield Ok::<Bytes, actix_web::Error>(Bytes::from(format!("data: {}\n\n", ev)));
        }
        // Persist + record the assistant turn.
        st.db.save("assistant", &full).await;
        let mut hist = st.history.lock().await;
        hist.push(brain::ChatMsg { role: "assistant".into(), content: full });
        if hist.len() > 40 {
            hist.drain(0..hist.len() - 40);
        }
        drop(hist);
        let ev = json!({ "type": "done", "word": "" }).to_string();
        yield Ok::<Bytes, actix_web::Error>(Bytes::from(format!("data: {}\n\n", ev)));
    };

    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .insert_header(("X-Accel-Buffering", "no"))
        .streaming(s)
}

fn sse_error(msg: &str) -> HttpResponse {
    let ev = json!({ "type": "error", "error": msg }).to_string();
    let s = futures_util::stream::once(async move {
        Ok::<Bytes, actix_web::Error>(Bytes::from(format!("data: {}\n\n", ev)))
    });
    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .streaming(s)
}

#[get("/api/files")]
async fn list_files(state: web::Data<AppState>) -> HttpResponse {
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
async fn get_file(q: web::Query<FileQuery>, state: web::Data<AppState>) -> HttpResponse {
    let name = q.name.trim();
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return HttpResponse::BadRequest().json(json!({ "error": "invalid file name" }));
    }
    let path = state.files_dir.join(name);
    let meta = match tokio::fs::metadata(&path).await {
        Ok(m) => m,
        Err(_) => return HttpResponse::NotFound().json(json!({ "error": "file not found" })),
    };

    if is_text(&name) {
        match tokio::fs::read_to_string(&path).await {
            Ok(content) => HttpResponse::Ok().json(json!({ "name": name, "content": content, "size": meta.len() })),
            Err(e) => HttpResponse::InternalServerError().json(json!({ "error": e.to_string() })),
        }
    } else {
        match tokio::fs::read(&path).await {
            Ok(bytes) => HttpResponse::Ok()
                .content_type(content_type(&name))
                .insert_header(("Content-Disposition", format!("inline; filename=\"{}\"", name)))
                .body(bytes),
            Err(e) => HttpResponse::InternalServerError().json(json!({ "error": e.to_string() })),
        }
    }
}

fn is_text(n: &str) -> bool {
    let ext = n.rsplit('.').next().unwrap_or("").to_lowercase();
    matches!(
        ext.as_str(),
        "txt" | "md" | "json" | "rs" | "js" | "jsx" | "ts" | "tsx"
            | "html" | "css" | "py" | "toml" | "yaml" | "yml" | "log" | "csv" | "sh"
    )
}

fn content_type(n: &str) -> &'static str {
    let ext = n.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "txt" | "md" => "text/plain; charset=utf-8",
        "json" => "application/json",
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "jsx" | "ts" | "tsx" => "text/javascript; charset=utf-8",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

const SAMPLE_WELCOME: &str =
    "# Pompei Leader Brain\n\nWelcome to Pompei. Ask the brain anything, or open a file to see it stream word by word.\n";

async fn ensure_sample_file(dir: &PathBuf) {
    let sample = dir.join("welcome.md");
    if !sample.exists() {
        let _ = tokio::fs::write(&sample, SAMPLE_WELCOME).await;
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let bind = std::env::var("BIND").unwrap_or_else(|_| "0.0.0.0".to_string());
    let model = std::env::var("GROQ_MODEL").unwrap_or_else(|_| brain::GROQ_DEFAULT_MODEL.to_string());
    let groq_url = std::env::var("GROQ_BASE_URL").unwrap_or_else(|_| brain::GROQ_DEFAULT_URL.to_string());

    // Five Groq keys, apikey-1 .. apikey-5.
    let keys: Vec<String> = (1..=5)
        .filter_map(|i| std::env::var(format!("GROQ_API_KEY_{}", i)).ok())
        .filter(|k| !k.trim().is_empty())
        .collect();

    let db = db::Db::init(std::env::var("DATABASE_URL").ok()).await;
    let files_dir = std::env::var("FILES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("files"));
    tokio::fs::create_dir_all(&files_dir).await?;
    ensure_sample_file(&files_dir).await;

    let key_count = keys.len();
    let state = web::Data::new(AppState {
        pool: brain::KeyPool::new(keys),
        model,
        groq_url,
        db,
        history: tokio::sync::Mutex::new(Vec::new()),
        files_dir,
    });

    log::info!(
        "Pompei Leader Brain — model {}, {} groq key(s), db={}",
        state.model,
        key_count,
        if state.db.enabled() { "NeonDB" } else { "in-memory" }
    );
    if key_count == 0 {
        log::warn!("No GROQ_API_KEY_* set — chat will report an error until real keys are added.");
    }

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(Logger::default())
            .wrap(Cors::permissive())
            .service(index)
            .service(health)
            .service(status)
            .service(chat)
            .service(list_files)
            .service(get_file)
    })
    .bind(format!("{}:{}", bind, port))?
    .run()
    .await
}
