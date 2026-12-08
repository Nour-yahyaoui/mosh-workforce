//! Mosh — Leader Brain. A raw Actix-web server.
//!
//! - `POST /api/chat`  : streaming chat. Tries models before rotating up to six Groq API keys,
//!   streams the reply back word-by-word over SSE. History is kept in memory
//!   and persisted to NeonDB.
//! - `GET /api/file`   : returns a file. Text files are streamed to the UI,
//!   highlighted and animated word by word; binary files are downloaded.
//! - `GET /`           : the shared Rust-embedded workspace (mosh-desk).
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
mod agents;
mod auth;
mod brain;
mod db;
mod files;
mod groq_pool;
mod lock;
mod provider;
mod provider_routes;
mod sse;
mod tools;
mod wall;

use std::path::PathBuf;

use actix_web::middleware::Logger;
use actix_web::web::Bytes;
use actix_web::{delete, get, post, web, App, HttpResponse, HttpServer};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use actix_cors::Cors;

pub struct AppState {
    /// Every configured provider, by role. Chat resolves its provider through this.
    pub providers: provider::Registry,
    pub pool: std::sync::Arc<brain::KeyPool>,
    pub model: String,
    pub groq_url: String,
    pub db: db::Db,
    pub files_dir: PathBuf,
    pub agent: agent::SupportAgent,
    pub research: agent::ResearchAgent,
    pub workspace:web::Data<mosh_desk::AppState>,
    pub workspace_root:PathBuf,
    pub workspace_registry:PathBuf,
    pub workspace_brain:String,
    pub workspace_port:u16,
}

#[derive(Deserialize)]
pub struct ChatRequest {
    message: String,
    /// The chat session this message belongs to. If absent, a new session is
    /// created so the reply still has clean, isolated context.
    #[serde(default)]
    session_id: Option<String>,
    /// `thinking` (planning, Groq) or `coding` (heavy work, Arena). Absent means thinking.
    #[serde(default)]
    role: Option<String>,
}

#[derive(Deserialize)]
struct FileQuery {
    name: String,
}

#[get("/")]
async fn index() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .insert_header(("Cache-Control","no-store"))
        .body(mosh_desk::workspace_html(true))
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
        "models": state.pool.models(),
        "routing": state.pool.status(),
        "providers": state.providers.describe(),
        "db": state.db.enabled(),
        "agents": agents::agents_status(&state),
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

#[get("/api/agents/status")]
async fn agents_status_handler(state: web::Data<AppState>) -> HttpResponse {
    HttpResponse::Ok().json(agents::agents_status(&state))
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
    // An unknown role is a client bug, not something to guess at: silently picking a
    // provider could send heavy work to the wrong account.
    let (role, settings) = match provider_routes::requested_role(&body)
        .and_then(|role| provider_routes::route_chat(&state, role))
    {
        Ok(resolved) => resolved,
        Err(message) => return HttpResponse::BadRequest().json(json!({ "error": message })),
    };

    // Resolve (or create) the chat session. A session gives Mosh isolated
    // context — a new session starts clean and never sees another chat's turns.
    let session_id = match &body.session_id {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => state.db.create_session("New chat").await,
    };

    if !state.db.allowed(&session_id){return HttpResponse::NotFound().json(json!({"error":"Session not found"}));}

    // Build context from THIS session's history only. Always inject the Mosh
    // system prompt first so the model stays in character.
    let prior = state.db.get_messages(&session_id).await;
    let was_empty = prior.is_empty();
    let mut messages = vec![brain::ChatMsg {
        role: "system".into(),
        content: brain::MOSH_SYSTEM_PROMPT.to_string(),
    }];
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

    // Open the stream on the provider this role resolved to.
    let account = match state.providers.account(role) {
        // Cloned because the response stream outlives this function's borrow of `state`;
        // the pool inside is an `Arc`, so this copies a pointer, not the keys.
        Some(account) => account.clone(),
        None => return sse_error("No provider is configured for this role"),
    };
    let resp = match provider::open(&account, &settings, &messages, true).await {
        Ok(r) => r,
        Err(e) => {
            log::error!("chat: provider stream failed: {}", e);
            return sse_error(&e);
        }
    };

    let st = state.clone();
    let sid = session_id.clone();
    let s = async_stream::stream! {
        let mut response = resp;
        let mut full = String::new();
        let mut failure = None;
        let mut heartbeat = tokio::time::interval(std::time::Duration::from_secs(15));
        for attempt in 0..=brain::MAX_CONTINUATIONS {
            let mut words = brain::word_stream(response).await;
            let mut turn = String::new();
            let mut reason = String::new();
            loop {
                tokio::select! {
                    _ = heartbeat.tick() => {
                        yield Ok::<Bytes, actix_web::Error>(Bytes::from_static(b": keep-alive\n\n"));
                    }
                    event = words.next() => {
                        match event {
                            Some(Ok(brain::StreamEvent::Text(word))) => {
                                full.push_str(&word);
                                turn.push_str(&word);
                                let ev = json!({ "type": "word", "word": word });
                                yield Ok(Bytes::from(format!("data: {}\n\n", ev)));
                            }
                            Some(Ok(brain::StreamEvent::Finished(r))) => { reason = r; break; }
                            Some(Err(err)) => { failure = Some(err); break; }
                            None => break,
                        }
                    }
                }
            }
            if failure.is_some() || reason == "stop" { break; }
            if reason != "length" || attempt == brain::MAX_CONTINUATIONS {
                failure = Some(format!("Response incomplete ({reason}). Your text is preserved; ask Mosh to continue."));
                break;
            }
            messages.push(brain::ChatMsg { role: "assistant".into(), content: turn });
            messages.push(brain::ChatMsg { role: "user".into(), content: brain::CONTINUE_PROMPT.into() });
            // Keep the proxy connection alive while the next model response opens.
            let next = provider::open(&account, &settings, &messages, true);
            tokio::pin!(next);
            let opened = loop {
                tokio::select! {
                    result = &mut next => break result,
                    _ = heartbeat.tick() => {
                        yield Ok(Bytes::from_static(b": keep-alive\n\n"));
                    }
                }
            };
            match opened {
                Ok(resp) => response = resp,
                Err(err) => { failure = Some(err); break; }
            }
        }
        // Preserve even a partial reply, but never label an interrupted answer done.
        if !full.is_empty() {
            st.db.save_message(&sid, "assistant", &full).await;
        }
        let ev = if let Some(error) = failure {
            json!({ "type": "error", "error": error, "session_id": sid })
        } else {
            json!({ "type": "done", "session_id": sid, "word": "" })
        };
        yield Ok(Bytes::from(format!("data: {}\n\n", ev)));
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
    if !state.db.allowed(&id){return HttpResponse::NotFound().finish();}
    let messages = state.db.get_messages(&id).await;
    HttpResponse::Ok().json(json!({ "session_id": id, "messages": messages }))
}

/// `DELETE /api/sessions/{id}` — delete a session and its messages.
#[delete("/api/sessions/{id}")]
async fn delete_session(path: web::Path<String>, state: web::Data<AppState>) -> HttpResponse {
    let id = path.into_inner();
    if !state.db.allowed(&id){return HttpResponse::NotFound().finish();}
    state.db.delete_session(&id).await;
    HttpResponse::Ok().json(json!({ "deleted": id }))
}

// ---------------------------------------------------------------------------
// Brain Orchestration Planner — decides which local agents + skills a request
// from `mosh-desk` needs, in execution order.
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct SkillSummaryInput {
    name: String,
    #[serde(default)]
    summary: String,
}

#[derive(Deserialize)]
struct OrchestratePlanRequest {
    message: String,
    #[serde(default)]
    skills: Vec<SkillSummaryInput>,
    #[serde(default)]
    memory_summary: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct PlannedAgentStep {
    id: String,
    name: String,
    role: String,
    task: String,
}

fn heuristic_plan(msg: &str, skills: &[SkillSummaryInput]) -> (String, String, Vec<PlannedAgentStep>, String) {
    let low = msg.to_lowercase();
    let has_skills = !skills.is_empty();
    let build_intent = [
        "build", "create", "make", "develop", "design", "implement", "integrate",
        "setup", "set up", "shop", "store", "app", "website", "page", "html",
        "javascript", "js", "css", "ui", "agent", "tool", "audit", "pipeline",
    ]
    .iter()
    .any(|w| low.contains(w));

    if !build_intent && !has_skills {
        return ("chat".to_string(), msg.to_string(), Vec::new(), String::new());
    }

    let mut steps: Vec<PlannedAgentStep> = Vec::new();
    let skill_note = if skills.is_empty() {
        String::new()
    } else {
        let names: Vec<&str> = skills.iter().map(|s| s.name.as_str()).collect();
        format!(" Apply uploaded skill(s): {}.", names.join(", "))
    };

    let wants_web_or_shop = ["shop", "store", "html", "css", "ui", "page", "website", "frontend", "dashboard", "landing"]
        .iter()
        .any(|w| low.contains(w));
    let wants_code = wants_web_or_shop
        || ["javascript", "js", "code", "script", "rust", "python", "api", "function", "app", "build", "create", "implement"]
            .iter()
            .any(|w| low.contains(w));

    if wants_code {
        steps.push(PlannedAgentStep {
            id: "coder".to_string(),
            name: "Software Engineer".to_string(),
            role: "Engineering".to_string(),
            task: format!(
                "Design the data structures, state management and core application logic for: \"{}\".{}",
                msg, skill_note
            ),
        });
    }

    if wants_web_or_shop {
        steps.push(PlannedAgentStep {
            id: "ui_builder".to_string(),
            name: "UI & Frontend Crafter".to_string(),
            role: "Interface".to_string(),
            task: format!(
                "Craft the responsive HTML/CSS interface and bind interactive controls to the coder agent's logic for: \"{}\".{}",
                msg, skill_note
            ),
        });
    }

    if low.contains("security") || low.contains("audit") || low.contains("secure") {
        steps.push(PlannedAgentStep {
            id: "security".to_string(),
            name: "Security Auditor".to_string(),
            role: "Security".to_string(),
            task: format!("Audit generated code and inputs for vulnerabilities: \"{}\".{}", msg, skill_note),
        });
    }

    if low.contains("research") || low.contains("study") || low.contains("analyze") || low.contains("market") {
        steps.push(PlannedAgentStep {
            id: "analyst".to_string(),
            name: "Data Analyst".to_string(),
            role: "Analysis".to_string(),
            task: format!("Analyze requirements, structure insights and validate assumptions for: \"{}\".{}", msg, skill_note),
        });
    }

    if low.contains("test") || low.contains("qa") || low.contains("verify") || steps.len() >= 2 {
        steps.push(PlannedAgentStep {
            id: "qa".to_string(),
            name: "QA & Tester".to_string(),
            role: "Quality".to_string(),
            task: format!(
                "Verify the merged implementation against the user goal and skill constraints, checking edge cases for: \"{}\".{}",
                msg, skill_note
            ),
        });
    }

    if steps.is_empty() {
        if has_skills {
            steps.push(PlannedAgentStep {
                id: "docs".to_string(),
                name: "Document Intelligence".to_string(),
                role: "Knowledge".to_string(),
                task: format!("Read and extract rules from the uploaded skill files for: \"{}\".", msg),
            });
        }
        steps.push(PlannedAgentStep {
            id: "operator".to_string(),
            name: "Operator".to_string(),
            role: "Operations".to_string(),
            task: format!("Execute the structured workflow step-by-step for: \"{}\".{}", msg, skill_note),
        });
    }

    let merge_strategy = format!(
        "Run {} agent(s) sequentially via local mosh-desk /agents, passing local memory + {} skill(s) into each step and merging artifacts into a unified deliverable.",
        steps.len(),
        skills.len()
    );
    ("orchestrate".to_string(), msg.to_string(), steps, merge_strategy)
}

/// `POST /api/orchestrate/plan` — Mosh Brain inspects the request from
/// `mosh-desk` (plus uploaded skill summaries & local memory) and decides
/// whether to run a multi-agent orchestration plan or direct chat.
#[post("/api/orchestrate/plan")]
async fn orchestrate_plan(
    body: web::Json<OrchestratePlanRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let msg = body.message.trim().to_string();
    if msg.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty message" }));
    }

    let (fallback_mode, fallback_goal, fallback_steps, fallback_merge) =
        heuristic_plan(&msg, &body.skills);

    // If chat-only and no skills attached, skip orchestration immediately.
    if fallback_mode == "chat" {
        return HttpResponse::Ok().json(json!({
            "mode": "chat",
            "goal": fallback_goal,
            "agents": [],
            "merge_strategy": "",
        }));
    }

    // Try asking the live Groq brain for a tailored JSON plan; fall back
    // cleanly to `heuristic_plan` if keys are unset or JSON parsing fails.
    let skill_desc = if body.skills.is_empty() {
        "None".to_string()
    } else {
        body.skills
            .iter()
            .map(|s| format!("- {}: {}", s.name, s.summary))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let planner_sys = "You are Mosh Brain's orchestration planner. Given a user request, \
        uploaded skill files, and local memory summary, output STRICT JSON ONLY (no markdown fences) \
        with shape: {\"mode\":\"orchestrate\"|\"chat\",\"goal\":\"short summary\",\
        \"merge_strategy\":\"how outputs merge\",\"agents\":[{\"id\":\"coder|ui_builder|qa|analyst|writer|summarizer|translator|explainer|operator|security|docs\",\
        \"name\":\"Agent Name\",\"role\":\"Role\",\"task\":\"Concrete step instruction\"}]}. \
        Pick 2-3 specialized agents in sequential order when building apps/UIs/code (e.g. coder for JS logic + ui_builder for HTML/CSS UI + qa for verification).";

    let planner_user = format!(
        "User request: {}\nUploaded skills:\n{}\nLocal memory summary:\n{}",
        msg,
        skill_desc,
        if body.memory_summary.trim().is_empty() {
            "None"
        } else {
            body.memory_summary.trim()
        }
    );

    let messages = vec![
        brain::ChatMsg {
            role: "system".into(),
            content: planner_sys.to_string(),
        },
        brain::ChatMsg {
            role: "user".into(),
            content: planner_user,
        },
    ];

    if let Ok(raw) = brain::complete_text(&state, &messages).await {
        let trimmed = raw
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();
        if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
            let mode = parsed
                .get("mode")
                .and_then(|v| v.as_str())
                .unwrap_or(&fallback_mode);
            if mode == "chat" && body.skills.is_empty() {
                return HttpResponse::Ok().json(json!({
                    "mode": "chat",
                    "goal": msg,
                    "agents": [],
                    "merge_strategy": "",
                }));
            }
            if let Some(arr) = parsed.get("agents").and_then(|a| a.as_array()) {
                let mut valid_steps = Vec::new();
                for item in arr {
                    if let Some(id) = item.get("id").and_then(|x| x.as_str()) {
                        if let Some(def) = agent::workforce_get(id) {
                            let task = item
                                .get("task")
                                .and_then(|x| x.as_str())
                                .unwrap_or("Execute assigned step")
                                .to_string();
                            valid_steps.push(PlannedAgentStep {
                                id: def.id.to_string(),
                                name: def.name.to_string(),
                                role: def.role.to_string(),
                                task,
                            });
                        }
                    }
                }
                if !valid_steps.is_empty() {
                    let goal = parsed
                        .get("goal")
                        .and_then(|x| x.as_str())
                        .unwrap_or(&fallback_goal);
                    let merge_strategy = parsed
                        .get("merge_strategy")
                        .and_then(|x| x.as_str())
                        .unwrap_or(&fallback_merge);
                    return HttpResponse::Ok().json(json!({
                        "mode": "orchestrate",
                        "goal": goal,
                        "agents": valid_steps,
                        "merge_strategy": merge_strategy,
                    }));
                }
            }
        }
    }

    HttpResponse::Ok().json(json!({
        "mode": fallback_mode,
        "goal": fallback_goal,
        "agents": fallback_steps,
        "merge_strategy": fallback_merge,
    }))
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

    if files::is_text(name) {
        match tokio::fs::read_to_string(&path).await {
            Ok(content) => HttpResponse::Ok().json(json!({ "name": name, "content": content, "size": meta.len() })),
            Err(e) => HttpResponse::InternalServerError().json(json!({ "error": e.to_string() })),
        }
    } else {
        match tokio::fs::read(&path).await {
            Ok(bytes) => HttpResponse::Ok()
                .content_type(files::content_type(name))
                .insert_header(("Content-Disposition", format!("inline; filename=\"{}\"", name)))
                .body(bytes),
            Err(e) => HttpResponse::InternalServerError().json(json!({ "error": e.to_string() })),
        }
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
    let models = groq_pool::configured_models(
        std::env::var("GROQ_MODELS").ok().as_deref(),
        std::env::var("GROQ_MODEL").ok().as_deref(),
    );
    let model = models[0].clone();
    let groq_url = std::env::var("GROQ_BASE_URL").unwrap_or_else(|_| brain::GROQ_DEFAULT_URL.to_string());

    let keys = groq_pool::configured_keys(|name| std::env::var(name).ok());

    // Thinking runs on Groq. Coding is Arena: expensive, so it is only built when a key
    // exists, and it is pinned to one model because Arena never falls back on its own.
    let thinking = provider::ProviderAccount::from_env(
        "Groq",
        "GROQ",
        brain::GROQ_DEFAULT_URL,
        groq_pool::DEFAULT_MODELS,
        |name| std::env::var(name).ok(),
    );
    let coding = provider::ProviderAccount::from_env(
        "Arena",
        "ARENA",
        provider::ARENA_DEFAULT_URL,
        &[provider::ARENA_ROUTER_MODEL],
        |name| std::env::var(name).ok(),
    );
    let providers = provider::Registry::new(thinking, coding);

    let db = db::Db::init(std::env::var("DATABASE_URL").ok()).await;
    let files_dir = std::env::var("FILES_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("files"));
    tokio::fs::create_dir_all(&files_dir).await?;
    files::ensure_sample_file(&files_dir).await;

    let key_count = keys.len();
    let agent = agent::SupportAgent::new(agent::WhatsAppConfig::from_env());
    let research = agent::ResearchAgent::new();
    let workspace_root=std::env::var("MOSH_WORKSPACE_DATA_DIR").map(PathBuf::from).unwrap_or_else(|_|files_dir.join(".workspace"));
    let workspace_registry=std::env::var("MOSH_REGISTRY_DIR").map(PathBuf::from).unwrap_or_else(|_|PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../registry"));
    let workspace_brain=format!("http://127.0.0.1:{port}");
    let workspace=mosh_desk::new_workspace(workspace_root.join("development"),workspace_registry.clone(),&workspace_brain,port).await?;
    let state = web::Data::new(AppState {
        providers,
        pool: std::sync::Arc::new(brain::KeyPool::new(keys, models)),
        model,
        groq_url,
        db,
        files_dir,
        agent,
        research,workspace,workspace_root,workspace_registry,workspace_brain,workspace_port:port,
    });

    log::info!(
        "Mosh Leader Brain — models {:?} (model-first failover), {} groq key(s), db={}",
        state.pool.models(),
        key_count,
        if state.db.enabled() { "NeonDB" } else { "in-memory" }
    );
    if state.pool.is_empty() {
        log::warn!("No GROQ_API_KEY_* set — chat will report an error until real keys are added.");
    }
    match state.providers.account(provider::Role::Coding) {
        Some(account) => log::info!(
            "Coding tier: {} ({}) — pinned to {:?}, so a failure never rotates across the balance",
            account.name,
            account.url,
            account.pool.models()
        ),
        None => log::warn!(
            "No ARENA_API_KEY_1 set — heavy work will run on the thinking provider instead."
        ),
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

    let auth = web::Data::new(auth::Auth::new(state.db.pool()).await?);
    let wall = web::Data::new(wall::WallState::new(std::env::var("WALL_OWNER_KEY").ok()));
    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .app_data(state.workspace.clone())
            .app_data(web::JsonConfig::default().limit(4*1024*1024))
            .configure(mosh_desk::configure_workspace)
            .app_data(auth.clone())
            .configure(auth::routes)
            .wrap(actix_web::middleware::from_fn(auth_gate))
            .app_data(wall.clone())
            .configure(wall::routes)
            .wrap(Logger::new("%a %U %s %D"))
            .wrap(Cors::permissive())
            .service(index)
            .service(health)
            .service(status)
            .service(provider_routes::list_providers)
            .service(provider_routes::test_provider)
            .service(chat)
            .service(create_session)
            .service(list_sessions)
            .service(session_messages)
            .service(delete_session)
            .service(orchestrate_plan)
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

async fn auth_gate(mut req:actix_web::dev::ServiceRequest,next:actix_web::middleware::Next<impl actix_web::body::MessageBody + 'static>)->Result<actix_web::dev::ServiceResponse<actix_web::body::BoxBody>,actix_web::Error>{
    let public=matches!(req.path(),"/"|"/api/health"|"/health") || req.path().starts_with("/auth/");
    if !auth::disabled() && req.path()=="/" {
        let Some(auth)=req.app_data::<web::Data<auth::Auth>>() else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"Server configuration error"}))))};
        if auth.identify(req.request()).await.is_none(){return Ok(req.into_response(HttpResponse::Ok().insert_header(("Cache-Control","no-store")).content_type("text/html; charset=utf-8").body(include_str!("../../../shared/login.html").replace("__LOGIN_URL__","/auth/github"))));}
    }
    if !auth::disabled() && (!public || req.path()=="/") {
        let Some(auth)=req.app_data::<web::Data<auth::Auth>>().cloned() else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"Server configuration error"}))))};
        let Some(account)=auth.identify(req.request()).await else{return Ok(req.into_response(HttpResponse::Unauthorized().insert_header(("Cache-Control","no-store")).json(json!({"error":"Continue with GitHub","login_url":"/auth/github"}))));};
        if !matches!(*req.method(),actix_web::http::Method::GET|actix_web::http::Method::HEAD|actix_web::http::Method::OPTIONS) && !auth::browser_write_allowed(req.request()){return Ok(req.into_response(HttpResponse::Forbidden().finish()));}
        if req.path().starts_with("/webhook/") || req.path().starts_with("/api/wall/") || req.path().starts_with("/api/desk/wall/") || req.path()=="/start-wall" {return Ok(req.into_response(HttpResponse::Forbidden().json(json!({"error":"Legacy shared integrations are disabled in account mode"}))));}
        let Some(base)=req.app_data::<web::Data<AppState>>().cloned() else{return Ok(req.into_response(HttpResponse::InternalServerError().json(json!({"error":"Server configuration error"}))))};
        let scoped=auth::scoped(&auth,&base,&account).await.map_err(actix_web::error::ErrorInternalServerError)?;
        let token=auth::bearer_token(req.request()).unwrap_or_default();
        scoped.workspace.storage.set_identity(&account.login,&format!("Bearer {token}")).await;
        let mut data=actix_web::dev::Extensions::new();data.insert(scoped.workspace.clone());data.insert(scoped);req.add_data_container(std::rc::Rc::new(data));
    }
    let mut response=next.call(req).await?.map_into_boxed_body();
    if !auth::disabled(){
        response.headers_mut().insert(actix_web::http::header::CACHE_CONTROL,actix_web::http::header::HeaderValue::from_static("no-store"));
        response.headers_mut().insert(actix_web::http::header::REFERRER_POLICY,actix_web::http::header::HeaderValue::from_static("no-referrer"));
    }
    Ok(response)
}
