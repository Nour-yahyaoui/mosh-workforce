//! Mosh — Leader Brain. A raw Actix-web server.
//!
//! This file is now only the composition root: configuration, shared state, the route mount
//! list, and the logging that says what came up. Each route group owns its own file.
//!
//! - `chat_sse`     — `POST /api/chat` (streaming, and the one route that spends money) and
//!   the session routes it creates.
//! - `planner`      — `POST /api/orchestrate/plan`, model plan with a heuristic fallback.
//! - `auth`         — the request gate, OAuth, and account-scoped workspaces.
//! - `provider_routes` — provider and quota status.
//! - `files`, `agent_routes`, `channels`, `wall` — files, agents/tools, WhatsApp, Arena Wall.
//! - `boundary`     — CORS on an exact allow-list, security headers, per-client limit on chat.
//!
//! Money rule for anyone touching `chat_sse::chat`: a heavy request claims a daily grant
//! *before* any provider is called, and a refusal is rendered by `quota::refusal`.

mod agent;
mod agent_routes;
mod agents;
mod auth;
mod boundary;
mod brain;
mod channels;
mod chat_sse;
mod db;
mod files;
mod groq_pool;
mod lock;
mod planner;
mod provider;
mod provider_routes;
mod quota;
mod sse;
mod tools;
mod wall;

use std::path::PathBuf;

use actix_web::middleware::Logger;
use actix_web::{get, web, App, HttpResponse, HttpServer};
use serde::Deserialize;
use serde_json::json;

pub struct AppState {
    /// Every configured provider, by role. Chat resolves its provider through this.
    pub providers: provider::Registry,
    /// CORS, security headers and the per-client limit; read again by `chat_sse`.
    pub boundary: web::Data<boundary::Boundary>,
    /// The free daily grant for heavy work.
    pub meter: quota::Meter,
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

#[get("/api/agents/status")]
async fn agents_status_handler(state: web::Data<AppState>) -> HttpResponse {
    HttpResponse::Ok().json(agents::agents_status(&state))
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
    let quota_policy = mosh_quota::Policy::from_env(|name| std::env::var(name).ok());
    let meter = quota::Meter::new(quota_policy, db.clone());
    // Where this process is allowed to exist. A public bind with authentication switched off,
    // or a plaintext origin on a public host, is refused here rather than served.
    let runtime = mosh_security::Runtime::from_env(|name| std::env::var(name).ok())
        .map_err(std::io::Error::other)?;
    let limiter = mosh_security::RateLimit::from_env(|name| std::env::var(name).ok())
        .map_err(std::io::Error::other)?;
    for warning in runtime.warnings() {
        log::warn!("{warning}");
    }
    if limiter.limit().is_none() {
        log::warn!("MOSH_CHAT_RATE_LIMIT=off — POST /api/chat is unthrottled by client");
    }
    let boundary = web::Data::new(boundary::Boundary {
        runtime,
        limiter: std::sync::Mutex::new(limiter),
        scripts: mosh_security::headers::Scripts::Inline,
    });
    let chat_limit = boundary
        .limiter
        .lock()
        .ok()
        .and_then(|limiter| limiter.limit())
        .map(|limit| format!("{} per {}s", limit.requests, limit.window.as_secs()))
        .unwrap_or_else(|| "off".to_string());
    log::info!(
        "Security boundary — profile {}, {} allowed origin(s), chat limit {}",
        boundary.runtime.profile,
        boundary.runtime.origins.origins().len(),
        chat_limit
    );

    let state = web::Data::new(AppState {
        providers,
        boundary: boundary.clone(),
        meter,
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
            .wrap(actix_web::middleware::from_fn(auth::gate))
            .app_data(boundary.clone())
            .app_data(wall.clone())
            .configure(wall::routes)
            .wrap(Logger::new("%a %U %s %D"))
            // Outermost of the three: every response, including one the gate refuses, carries
            // the security headers, and a flood is stopped before it reaches the gate.
            .wrap(actix_web::middleware::from_fn(boundary::apply))
            .service(index)
            .service(health)
            .service(status)
            .service(provider_routes::list_providers)
            .service(provider_routes::test_provider)
            .service(provider_routes::quota_status)
            .service(chat_sse::chat)
            .service(chat_sse::create_session)
            .service(chat_sse::list_sessions)
            .service(chat_sse::session_messages)
            .service(chat_sse::delete_session)
            .service(planner::orchestrate_plan)
            .service(files::list_files)
            .service(files::get_file)
            .service(channels::whatsapp_verify)
            .service(channels::whatsapp_webhook)
            .service(agents_status_handler)
            .service(channels::support_test)
            .service(agent_routes::research_query)
            .service(agent_routes::list_tools)
            .service(agent_routes::run_tool)
            .service(agent_routes::list_agents)
            .service(agent_routes::run_agent)
    })
    .bind(format!("{}:{}", bind, port))?
    .run()
    .await
}

