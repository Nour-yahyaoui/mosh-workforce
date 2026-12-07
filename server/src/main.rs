//! Mosh — Leader Brain. A raw Actix-web server.
//!
//! - `POST /api/chat`  : streaming chat. Rotates through five Groq API keys,
//!   streams the reply back word-by-word over SSE. History is kept in memory
//!   and persisted to NeonDB.
//! - `GET /api/file`   : returns a file. Text files are streamed to the UI,
//!   highlighted and animated word by word; binary files are downloaded.
//! - `GET /`           : the glassmorphism UI (embedded in ui.rs).
//!
//! Agents:
//! - `GET  /webhook/whatsapp`        — WhatsApp webhook verification handshake
//! - `POST /webhook/whatsapp`        — inbound WhatsApp messages (support agent)
//! - `GET  /api/agents/status`       — agent configuration + liveness
//! - `POST /api/agents/support/test` — generate a support reply (dev helper)
//! - `POST /api/agents/research`     — run a research query, return a report
//!
//! Tools:
//! - `GET  /api/tools`            — list all registered tools
//! - `POST /api/tools/{id}`       — invoke a tool with arguments

mod agent;
mod brain;
mod db;
mod tools;
mod ui;

use std::path::PathBuf;

use actix_web::middleware::Logger;
use actix_web::web::Bytes;
use actix_web::{get, post, web, App, HttpResponse, HttpServer};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use actix_cors::Cors;

pub struct AppState {
    pub pool: brain::KeyPool,
    pub model: String,
    pub groq_url: String,
    pub db: db::Db,
    pub files_dir: PathBuf,
    pub agent: agent::SupportAgent,
    pub research: agent::ResearchAgent,
}

#[derive(Deserialize)]
struct ChatRequest {
    message: String,
    /// The chat session this message belongs to. If absent, a new session is
    /// created so the reply still has clean, isolated context.
    #[serde(default)]
    session_id: Option<String>,
}

#[derive(Deserialize)]
struct FileQuery {
    name: String,
}

#[get("/")]
async fn index() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(ui::index())
}

#[get("/api/health")]
async fn health() -> HttpResponse {
    HttpResponse::Ok().json(json!({ "status": "ok" }))
}

#[get("/api/status")]
async fn status(state: web::Data<AppState>) -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "name": "mosh-brain",
        "model": state.model,
        "groq_url": state.groq_url,
        "keys": state.pool.len(),
        "db": state.db.enabled(),
        "agents": agents_status(&state),
    }))
}

// ---------------------------------------------------------------------------
// Customer Support Agent — WhatsApp Cloud API
// ---------------------------------------------------------------------------

/// `GET /webhook/whatsapp` — verify the webhook subscription handshake.
#[get("/webhook/whatsapp")]
async fn whatsapp_verify(
    q: web::Query<std::collections::HashMap<String, String>>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let mode = q.get("hub.mode").cloned().unwrap_or_default();
    let token = q.get("hub.verify_token").cloned().unwrap_or_default();
    let challenge = q.get("hub.challenge").cloned().unwrap_or_default();
    match state.agent.verify(&mode, &token, &challenge) {
        Some(c) => HttpResponse::Ok()
            .content_type("text/plain; charset=utf-8")
            .body(c),
        None => HttpResponse::Forbidden().body("verification failed"),
    }
}

/// `POST /webhook/whatsapp` — receive inbound WhatsApp messages. We acknowledge
/// immediately and process in the background so Meta never times out / retries.
#[post("/webhook/whatsapp")]
async fn whatsapp_webhook(body: web::Bytes, state: web::Data<AppState>) -> HttpResponse {
    let payload: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(e) => {
            return HttpResponse::BadRequest()
                .json(json!({ "error": format!("invalid json: {}", e) }))
        }
    };

    if !state.agent.enabled() {
        return HttpResponse::ServiceUnavailable().json(json!({
            "error": "WhatsApp agent is not configured — set WHATSAPP_PHONE_NUMBER_ID, WHATSAPP_ACCESS_TOKEN and WHATSAPP_VERIFY_TOKEN"
        }));
    }

    let st = state.clone();
    actix_web::rt::spawn(async move {
        let summary = st.agent.handle_webhook(&st, &payload).await;
        log::info!("[whatsapp-webhook] {}", summary);
    });

    HttpResponse::Ok().json(json!({ "status": "ok" }))
}

#[derive(Deserialize)]
struct SupportTestRequest {
    message: String,
    #[serde(default)]
    to: Option<String>,
}

/// `POST /api/agents/support/test` — run the support agent on a message and
/// return the reply. If `to` is given and WhatsApp is configured, also send it.
#[post("/api/agents/support/test")]
async fn support_test(
    body: web::Json<SupportTestRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let msg = body.message.trim().to_string();
    if msg.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty message" }));
    }
    let wa_id = body
        .to
        .clone()
        .unwrap_or_else(|| "test-customer".to_string());

    let reply = state.agent.generate_reply(&state, &wa_id, &msg).await;

    let sent = match &body.to {
        Some(to) if state.agent.enabled() => {
            match state.agent.send_text(to, &reply).await {
                Ok(()) => Some(true),
                Err(e) => {
                    log::error!("[support-test] send failed: {}", e);
                    Some(false)
                }
            }
        }
        _ => None,
    };

    HttpResponse::Ok().json(json!({
        "wa_id": wa_id,
        "reply": reply,
        "sent": sent,
    }))
}

/// Build the agents status block (used by /api/status and /api/agents/status).
fn agents_status(state: &AppState) -> Value {
    let wa = state.agent.whatsapp.as_ref();
    json!({
        "support": {
            "name": "Customer Support",
            "channel": "whatsapp",
            "enabled": state.agent.enabled(),
            "phone_number_id": wa.map(|w| w.phone_number_id.clone()),
            "graph_version": wa.map(|w| w.graph_version.clone()),
            "webhook_url": wa.map(|w| w.webhook_url.clone()),
            "webhook_path": "/webhook/whatsapp",
            "conversations": state.agent.conversations.lock().unwrap().len(),
        },
        "research": {
            "name": "Research",
            "channel": "brain",
            "enabled": state.research.enabled(),
            "brain_powered": true,
            "model": state.model,
            "queries": state.research.queries(),
            "endpoint": "/api/agents/research",
        },
        "tools": {
            "count": tools::registry().len(),
            "endpoint": "/api/tools",
        },
        "workforce": {
            "count": agent::WORKFORCE.len(),
            "agents": agent::WORKFORCE.iter().map(|a| a.id).collect::<Vec<_>>(),
            "endpoint": "/api/agents",
        }
    })
}

#[get("/api/agents/status")]
async fn agents_status_handler(state: web::Data<AppState>) -> HttpResponse {
    HttpResponse::Ok().json(agents_status(&state))
}

#[derive(Deserialize)]
struct ResearchRequest {
    topic: String,
    #[serde(default)]
    focus: Option<String>,
    #[serde(default)]
    depth: Option<String>,
}

/// `POST /api/agents/research` — run a research query through the research
/// agent and return a structured report. `focus` and `depth` are optional;
/// `depth` accepts `brief`, `standard` (default), or `deep`.
#[post("/api/agents/research")]
async fn research_query(
    body: web::Json<ResearchRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let topic = body.topic.trim().to_string();
    if topic.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty topic" }));
    }
    let focus = body.focus.clone().unwrap_or_default();
    let depth = body
        .depth
        .clone()
        .unwrap_or_else(|| "standard".to_string());

    let report = state.research.research(&state, &topic, &focus, &depth).await;

    HttpResponse::Ok().json(json!({
        "topic": topic,
        "focus": focus,
        "depth": depth,
        "report": report,
    }))
}

/// `GET /api/tools` — list every registered Mosh tool.
#[get("/api/tools")]
async fn list_tools() -> HttpResponse {
    let tools = tools::registry();
    let list: Vec<Value> = tools.iter().map(tools::tool_json).collect();
    HttpResponse::Ok().json(json!({
        "count": list.len(),
        "tools": list,
    }))
}

/// `GET /api/agents` — list the full Mosh workforce (support, research, + the
/// brain-powered agent roster).
#[get("/api/agents")]
async fn list_agents(state: web::Data<AppState>) -> HttpResponse {
    let wa = state.agent.whatsapp.as_ref();
    let workforce: Vec<Value> = agent::WORKFORCE.iter().map(agent::agent_def_json).collect();
    HttpResponse::Ok().json(json!({
        "count": 2 + agent::WORKFORCE.len(),
        "agents": [
            {
                "id": "support",
                "name": "Customer Support",
                "role": "Communication",
                "description": "Customer support over the WhatsApp Cloud API.",
                "channel": "whatsapp",
                "enabled": state.agent.enabled(),
                "phone_number_id": wa.map(|w| w.phone_number_id.clone()),
            },
            {
                "id": "research",
                "name": "Research",
                "role": "Research",
                "description": "Structured research reports from the Mosh brain.",
                "channel": "brain",
                "enabled": state.research.enabled(),
                "queries": state.research.queries(),
            },
            { "workforce": workforce },
        ]
    }))
}

#[derive(Deserialize)]
struct AgentRunRequest {
    input: String,
    #[serde(default)]
    context: Option<String>,
}

/// `POST /api/agents/{id}` — invoke a brain-powered workforce agent by id and
/// return its reply. Body: `{ "input": "…", "context"?: "…" }`.
#[post("/api/agents/{id}")]
async fn run_agent(
    path: web::Path<String>,
    body: web::Json<AgentRunRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let id = path.into_inner();
    let input = body.input.trim().to_string();
    if input.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty input" }));
    }
    let context = body.context.clone().unwrap_or_default();

    match agent::workforce_respond(&state, &id, &input, &context).await {
        Ok(reply) => HttpResponse::Ok().json(json!({
            "agent": id,
            "reply": reply,
        })),
        Err(e) => {
            if e.starts_with("unknown agent") {
                HttpResponse::NotFound().json(json!({ "agent": id, "error": e }))
            } else {
                HttpResponse::BadRequest().json(json!({ "agent": id, "error": e }))
            }
        }
    }
}

/// `POST /api/tools/{id}` — invoke a tool by id with a JSON argument object.
#[post("/api/tools/{id}")]
async fn run_tool(
    path: web::Path<String>,
    body: web::Json<Value>,
) -> HttpResponse {
    let id = path.into_inner();
    match tools::invoke(&id, &body.0) {
        Ok(result) => HttpResponse::Ok().json(json!({
            "tool": id,
            "result": result,
        })),
        Err(e) => HttpResponse::BadRequest().json(json!({
            "tool": id,
            "error": e,
        })),
    }
}

#[post("/api/chat")]
async fn chat(body: web::Json<ChatRequest>, state: web::Data<AppState>) -> HttpResponse {
    let user_msg = body.message.trim().to_string();
    if user_msg.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty message" }));
    }

    // Resolve (or create) the chat session. A session gives Mosh isolated
    // context — a new session starts clean and never sees another chat's turns.
    let session_id = match &body.session_id {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => state.db.create_session("New chat").await,
    };

    // Build context from THIS session's history only. Always inject the Mosh
    // system prompt first so the model stays in character.
    let prior = state.db.get_messages(&session_id).await;
    let was_empty = prior.is_empty();
    let mut messages = Vec::new();
    messages.push(brain::ChatMsg {
        role: "system".into(),
        content: brain::MOSH_SYSTEM_PROMPT.to_string(),
    });
    let start = prior.len().saturating_sub(20);
    for m in prior.into_iter().skip(start) {
        messages.push(brain::ChatMsg {
            role: m.role,
            content: m.content,
        });
    }
    state.db.save_message(&session_id, "user", &user_msg).await;
    // Auto-title the session from the first message.
    if was_empty {
        let title: String = user_msg.chars().take(40).collect();
        state.db.rename_session(&session_id, &title).await;
    }
    messages.push(brain::ChatMsg {
        role: "user".into(),
        content: user_msg.clone(),
    });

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
    let sid = session_id.clone();
    let s = async_stream::stream! {
        let mut words = words;
        let mut full = String::new();
        while let Some(word) = words.next().await {
            full.push_str(&word);
            let ev = json!({ "type": "word", "word": word }).to_string();
            yield Ok::<Bytes, actix_web::Error>(Bytes::from(format!("data: {}\n\n", ev)));
        }
        // Persist + record the assistant turn in this session.
        st.db.save_message(&sid, "assistant", &full).await;
        let ev = json!({ "type": "done", "session_id": sid, "word": "" }).to_string();
        yield Ok::<Bytes, actix_web::Error>(Bytes::from(format!("data: {}\n\n", ev)));
    };

    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .insert_header(("X-Accel-Buffering", "no"))
        .streaming(s)
}

// ---------------------------------------------------------------------------
// Chat sessions — separate, persisted chats so each one keeps its own context.
// (Verified by CI: lint + build + smoke test.)
// ---------------------------------------------------------------------------

/// `POST /api/sessions` — create a new chat session. Returns its id.
#[post("/api/sessions")]
async fn create_session(state: web::Data<AppState>) -> HttpResponse {
    let id = state.db.create_session("New chat").await;
    HttpResponse::Ok().json(json!({ "session_id": id }))
}

/// `GET /api/sessions` — list all chat sessions (most recent first).
#[get("/api/sessions")]
async fn list_sessions(state: web::Data<AppState>) -> HttpResponse {
    let sessions = state.db.list_sessions().await;
    HttpResponse::Ok().json(json!({ "count": sessions.len(), "sessions": sessions }))
}

/// `GET /api/sessions/{id}/messages` — get a session's full message history.
#[get("/api/sessions/{id}/messages")]
async fn session_messages(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let id = path.into_inner();
    let messages = state.db.get_messages(&id).await;
    HttpResponse::Ok().json(json!({ "session_id": id, "messages": messages }))
}

/// `DELETE /api/sessions/{id}` — delete a session and its messages.
#[delete("/api/sessions/{id}")]
async fn delete_session(path: web::Path<String>, state: web::Data<AppState>) -> HttpResponse {
    let id = path.into_inner();
    state.db.delete_session(&id).await;
    HttpResponse::Ok().json(json!({ "deleted": id }))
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
    "# Mosh Leader Brain\n\nWelcome to Mosh. Ask the brain anything, or open a file to see it stream word by word.\n";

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
    let agent = agent::SupportAgent::new(agent::WhatsAppConfig::from_env());
    let research = agent::ResearchAgent::new();
    let state = web::Data::new(AppState {
        pool: brain::KeyPool::new(keys),
        model,
        groq_url,
        db,
        files_dir,
        agent,
        research,
    });

    log::info!(
        "Mosh Leader Brain — model {}, {} groq key(s), db={}",
        state.model,
        key_count,
        if state.db.enabled() { "NeonDB" } else { "in-memory" }
    );
    if key_count == 0 {
        log::warn!("No GROQ_API_KEY_* set — chat will report an error until real keys are added.");
    }
    if state.agent.enabled() {
        log::info!(
            "Support agent (WhatsApp) enabled — phone_number_id={}, webhook=/webhook/whatsapp",
            state.agent.whatsapp.as_ref().map(|w| w.phone_number_id.as_str()).unwrap_or("?")
        );
    } else {
        log::warn!(
            "Support agent (WhatsApp) not configured — set WHATSAPP_PHONE_NUMBER_ID, WHATSAPP_ACCESS_TOKEN, WHATSAPP_VERIFY_TOKEN to enable."
        );
    }
    log::info!(
        "Research agent enabled — brain-powered research reports at /api/agents/research"
    );
    log::info!(
        "Tool ecosystem — {} tools registered at /api/tools",
        tools::registry().len()
    );
    log::info!(
        "Workforce — {} brain-powered agents at /api/agents ({} total with support + research)",
        agent::WORKFORCE.len(),
        2 + agent::WORKFORCE.len()
    );

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .wrap(Logger::default())
            .wrap(Cors::permissive())
            .service(index)
            .service(health)
            .service(status)
            .service(chat)
            .service(create_session)
            .service(list_sessions)
            .service(session_messages)
            .service(delete_session)
            .service(list_files)
            .service(get_file)
            .service(whatsapp_verify)
            .service(whatsapp_webhook)
            .service(agents_status_handler)
            .service(support_test)
            .service(research_query)
            .service(list_tools)
            .service(run_tool)
            .service(list_agents)
            .service(run_agent)
    })
    .bind(format!("{}:{}", bind, port))?
    .run()
    .await
}
