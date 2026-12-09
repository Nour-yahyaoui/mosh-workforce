//! `mosh-desk` — Pure-Rust local agent console, `/agents` gateway, skill
//! manager, and local memory orchestrator for `mosh-brain`.

mod build_info;
mod routes;
mod auth;
mod models;
mod neon;
mod neon_secrets;
mod wall;
mod neon_schema;
mod neon_pg;
mod orchestrator;
mod gateway;
mod paths;
mod registry;
mod storage;
mod project;
mod proxies;
mod ui;
mod sse;
mod brain_link;

use std::path::PathBuf;

use actix_cors::Cors;
use actix_web::web::Bytes;
use actix_web::{delete, get, post, web, App, HttpResponse, HttpServer};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::models::SkillRef;
use crate::storage::DeskStorage;

pub struct AppState {
    pub storage: DeskStorage,
    pub hosted: bool,
    pub port: u16,
    pub neon: neon::NeonState,
    pub wall: wall::DeskWall,
}

/// Backwards-compatible alias for the rest of this module.
fn resolve_paths() -> (PathBuf, PathBuf, PathBuf) {
    paths::resolve()
}

fn sse(payload: Value) -> Bytes {
    Bytes::from(format!("data: {}\n\n", payload))
}

// ============================================================================
// UI & Health
// ============================================================================

#[get("/")]
async fn serve_ui() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .insert_header(("Cache-Control", "no-store, no-cache, must-revalidate, max-age=0"))
        .insert_header(("Pragma", "no-cache"))
        .insert_header(("X-Mosh-UI-Design", build_info::DESIGN))
        .insert_header(("X-Mosh-UI-Fingerprint", build_info::UI_FINGERPRINT))
        .body(ui::index())
}

#[get("/health")]
async fn health(app: web::Data<AppState>) -> HttpResponse {
    let local_agents = registry::list_local_agents(&app.storage.agents_dir).await;
    let installed = local_agents.iter().filter(|a| a.installed).count();
    HttpResponse::Ok().insert_header(("Cache-Control", "no-store")).json(json!({
        "status": "ok",
        "service": "mosh-desk",
        "build": build_info::details(),
        "gateway": "/agents",
        "installed_agents": installed,
        "available_agents": local_agents.len(),
    }))
}

/// Inspect this process without opening Settings or confusing it with an old binary.
#[get("/api/desk/build")]
async fn get_build_info() -> HttpResponse {
    HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(build_info::details())
}

// ============================================================================
// Desk State, Config, Skills & Local `/agents` Management
// ============================================================================

#[get("/api/desk/state")]
async fn get_desk_state(app: web::Data<AppState>) -> HttpResponse {
    let mut snap = app.storage.snapshot().await;
    if !auth::disabled() || app.hosted {snap.token.clear();}
    let local_agents = registry::list_local_agents(&app.storage.agents_dir).await;
    let skills = app.storage.list_skills().await;
    HttpResponse::Ok().json(json!({
        "state": snap,
        "local_agents": local_agents,
        "skills": skills,
    }))
}

#[derive(Deserialize)]
struct ConfigPatch {
    brain_url: Option<String>,
    token: Option<String>,
    user: Option<String>,
}

#[post("/api/desk/config")]
async fn update_config(app: web::Data<AppState>, body: web::Json<ConfigPatch>) -> HttpResponse {
    let p = body.into_inner();
    if !auth::disabled(){return HttpResponse::Forbidden().json(json!({"error":"Account identity and brain URL are managed by GitHub sign-in and server configuration"}));}
    let updated = app.storage.update_config(p.brain_url, p.token, p.user).await;
    app.storage
        .record_activity("settings.save", "brain_url", &updated.brain_url)
        .await;
    HttpResponse::Ok().json(json!({ "ok": true, "state": updated }))
}

#[get("/api/desk/brain-health")]
async fn brain_health(app: web::Data<AppState>) -> HttpResponse {
    let snap = app.storage.snapshot().await;
    let url = format!("{}/api/health", snap.brain_url.trim_end_matches('/'));
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
    {
        Ok(c) => c,
        Err(e) => return HttpResponse::Ok().json(json!({ "ok": false, "error": e.to_string() })),
    };
    let response = match client.get(&url).send().await {
        Ok(r) if r.status() == reqwest::StatusCode::NOT_FOUND => {
            client
                .get(format!("{}/health", snap.brain_url.trim_end_matches('/')))
                .send()
                .await
        }
        response => response,
    };
    match response {
        Ok(r) if r.status().is_success() => {
            let detail = r.json::<Value>().await.unwrap_or_else(|_| json!({}));
            HttpResponse::Ok().json(json!({ "ok": true, "brain": detail }))
        }
        Ok(r) => HttpResponse::Ok().json(json!({ "ok": false, "status": r.status().as_u16() })),
        Err(e) => HttpResponse::Ok().json(json!({ "ok": false, "error": e.to_string() })),
    }
}

#[derive(Deserialize)]
struct UploadSkillBody {
    name: String,
    content: String,
}

#[get("/api/desk/skills")]
async fn list_skills_route(app: web::Data<AppState>) -> HttpResponse {
    HttpResponse::Ok().json(json!({ "skills": app.storage.list_skills().await }))
}

#[post("/api/desk/skills")]
async fn upload_skill_route(
    app: web::Data<AppState>,
    body: web::Json<UploadSkillBody>,
) -> HttpResponse {
    let b = body.into_inner();
    if b.name.trim().is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "name required" }));
    }
    let saved = app.storage.save_skill(&b.name, &b.content).await;
    HttpResponse::Ok().json(SkillRef {
        id: saved.id,
        name: saved.name,
        size: saved.size,
    })
}

#[delete("/api/desk/skills/{id}")]
async fn delete_skill_route(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    app.storage.delete_skill(&id.into_inner()).await;
    HttpResponse::Ok().json(json!({ "ok": true }))
}

#[post("/api/desk/local-agents/{id}/install")]
async fn install_local_agent(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    let agent_id = id.into_inner();
    let gw_url = format!("http://127.0.0.1:{}/agents", app.port);
    match registry::download_agent_from_github(
        &app.storage.agents_dir,
        &app.storage.registry_dir,
        &agent_id,
        &gw_url,
    )
    .await
    {
        Ok((manifest, src)) => {
            app.storage
                .record_activity("agent.download", &manifest.id, &format!("installed from {}", src))
                .await;
            HttpResponse::Ok().json(json!({ "ok": true, "manifest": manifest, "source": src }))
        }
        Err(e) => HttpResponse::BadRequest().json(json!({ "error": e })),
    }
}

#[delete("/api/desk/local-agents/{id}")]
async fn uninstall_local_agent(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    let agent_id = id.into_inner();
    match registry::uninstall_agent(&app.storage.agents_dir, &agent_id).await {
        Ok(()) => {
            app.storage
                .record_activity("agent.remove", &agent_id, "removed from /agents")
                .await;
            HttpResponse::Ok().json(json!({ "ok": true }))
        }
        Err(e) => HttpResponse::BadRequest().json(json!({ "error": e })),
    }
}

// ============================================================================
// Chat Lifecycle
// ============================================================================

#[post("/api/desk/chats")]
async fn create_chat_route(app: web::Data<AppState>) -> HttpResponse {
    let snap = app.storage.snapshot().await;
    let mut remote_sid = String::new();
    if let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
    {
        let mut req = client
            .post(format!("{}/api/sessions", snap.brain_url.trim_end_matches('/')))
            .json(&json!({ "title": "New chat" }));
        if !snap.token.is_empty() {
            req = req.header("Authorization", &snap.token);
        }
        if let Ok(resp) = req.send().await {
            if let Ok(v) = resp.json::<Value>().await {
                if let Some(s) = v
                    .get("session_id")
                    .or_else(|| v.get("id"))
                    .and_then(|x| x.as_str())
                {
                    remote_sid = s.to_string();
                }
            }
        }
    }
    let chat = app.storage.create_chat(remote_sid, "New chat").await;
    app.storage
        .record_activity("chat.new", &chat.id, "Created new chat with local memory")
        .await;
    HttpResponse::Ok().json(chat)
}

#[delete("/api/desk/chats/{id}")]
async fn delete_chat_route(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    let chat_id = id.into_inner();
    if !neon::revoke_for_chat(&app,&chat_id).await { return HttpResponse::Conflict().json(json!({"error":"SQL is executing in this chat. Wait for its result before deleting the conversation."})); }
    if let Some(remote_sid) = app.storage.delete_chat(&chat_id).await {
        let snap = app.storage.snapshot().await;
        if let Ok(client) = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(4))
            .build()
        {
            let _ = client
                .delete(format!(
                    "{}/api/sessions/{}",
                    snap.brain_url.trim_end_matches('/'),
                    remote_sid
                )).header("Authorization", &snap.token)
                .send()
                .await;
        }
    }
    app.storage
        .record_activity("chat.delete", &chat_id, "Deleted chat & local memory")
        .await;
    HttpResponse::Ok().json(json!({ "ok": true }))
}

/// Pure render/version commands work without starting a server, opening a port,
/// connecting to the brain, or creating any memory/skill directories.
fn handle_cli(args: &[String]) -> std::io::Result<bool> {
    match args {
        [] => Ok(false),
        [flag] if flag == "--version" || flag == "-V" => {
            println!("{}", build_info::description());
            Ok(true)
        }
        [flag, output] if flag == "--export-ui" => {
            std::fs::write(output, ui::index())?;
            println!("Exported {} to {}", build_info::description(), output);
            Ok(true)
        }
        [flag] if flag == "--help" || flag == "-h" => {
            println!("mosh-desk\n  (no args)          Start the local workspace\n  --version         Show executable/UI build identity\n  --export-ui PATH  Export this binary's embedded HTML without starting a server\n\nIf you still see a teal dashboard, stop the old process, rebuild with make desk, and check /api/desk/build.");
            Ok(true)
        }
        _ => Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "Usage: mosh-desk [--version | --export-ui PATH | --help]")),
    }
}

// ============================================================================
// Main Entrypoint
// ============================================================================

async fn bind_workspace(port: u16) -> std::io::Result<std::net::TcpListener> {
    match std::net::TcpListener::bind(("0.0.0.0", port)) {
        Ok(listener) => Ok(listener),
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            let running = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(2))
                .build()
            {
                Ok(client) => match client.get(format!("http://127.0.0.1:{port}/health")).send().await {
                    Ok(response) => response.json::<Value>().await.ok(),
                    Err(_) => None,
                },
                Err(_) => None,
            };
            let detail = match running.as_ref() {
                Some(value) if value.get("service").and_then(Value::as_str) == Some("mosh-desk") => {
                    match value.pointer("/build/design").and_then(Value::as_str) {
                        Some(design) => format!("A mosh-desk process ({design}) is already running."),
                        None => "An older mosh-desk without the monochrome build identity is already running.".into(),
                    }
                }
                _ => "Another process is already using this port.".into(),
            };
            Err(std::io::Error::new(error.kind(), format!(
                "Port {port} is occupied. {detail}\nThe new workspace did NOT start. Stop the previous process with Ctrl+C in its terminal, then run make desk again.\nTo run alongside it instead: MOSH_DESK_PORT=3001 make desk\nRequested build: {}", build_info::description()
            )))
        }
        Err(error) => Err(error),
    }
}

pub async fn run() -> std::io::Result<()> {
    if handle_cli(&std::env::args().skip(1).collect::<Vec<_>>())? {
        return Ok(());
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let port: u16 = std::env::var("MOSH_DESK_PORT")
        .or_else(|_| std::env::var("PORT"))
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);

    let listener = bind_workspace(port).await?;
    let (data_dir, agents_dir, registry_dir) = resolve_paths();
    let storage = DeskStorage::init(data_dir.clone(), agents_dir.clone(), registry_dir).await?;

    log::info!("{}", build_info::description());
    log::info!(
        "mosh-desk listening on http://0.0.0.0:{} (local /agents dir: {}, gateway: http://127.0.0.1:{}/agents)",
        port,
        agents_dir.display(),
        port
    );

    let shared = web::Data::new(AppState { storage, hosted:false, port, neon: neon::NeonState::new(), wall: wall::DeskWall::new() });

    let auth=web::Data::new(auth::Auth::new()?);
    HttpServer::new(move || {
        App::new()
            .app_data(auth.clone())
            .configure(auth::routes)
            .wrap(actix_web::middleware::from_fn(auth::gate))
            .wrap(Cors::permissive())
            .app_data(shared.clone())
            .app_data(web::JsonConfig::default().limit(4 * 1024 * 1024))
            .service(serve_ui)
            .service(health)
            .configure(configure_workspace)
    })
    .listen(listener)?
    .run()
    .await
}

/// The same workspace HTTP surface is mounted by the standalone desk and brain.
/// Authentication is always supplied by the host; do not expose these routes alone.
pub fn configure_workspace(config:&mut web::ServiceConfig){
    config
        .service(get_build_info)
        .configure(project::routes)
        .configure(neon::routes)
        .configure(wall::routes)
        .service(gateway::inspect_agents_gateway)
        .service(gateway::post_agents_gateway)
        .service(get_desk_state)
        .service(update_config)
        .service(brain_health)
        .service(list_skills_route)
        .service(upload_skill_route)
        .service(delete_skill_route)
        .service(install_local_agent)
        .service(uninstall_local_agent)
        .service(create_chat_route)
        .service(delete_chat_route)
        .service(routes::chat::send_chat_message)
        .service(routes::chat::stream_direct_chat)
        .service(routes::runs::execute_run_route)
        .service(routes::runs::cancel_run_route)
        .service(proxies::list_all_files)
        .service(proxies::get_local_file)
        .service(proxies::clear_activity_route)
        .service(proxies::reset_usage_route)
        .service(proxies::brain_proxy_status)
        .service(proxies::brain_proxy_providers)
        .service(proxies::brain_proxy_quota)
        .service(proxies::brain_proxy_research)
        .service(proxies::brain_proxy_tools)
        .service(proxies::brain_proxy_invoke_tool)
        .service(proxies::brain_proxy_file);
}

pub fn workspace_html(hosted:bool)->String{
    let html=ui::index();
    if hosted {html.replace("data-ui-design=", "data-workspace-host=\"brain\" data-ui-design=").replace("<title>mosh-desk — Your AI workspace</title>","<title>Mosh online — Your AI workspace</title>")}
    else{html}
}

pub async fn new_workspace(data_dir:PathBuf,registry_dir:PathBuf,brain:&str,port:u16)->std::io::Result<web::Data<AppState>>{
    let storage=DeskStorage::init(data_dir.clone(),data_dir.join("agents"),registry_dir).await?;
    storage.set_account_brain(brain).await;
    Ok(web::Data::new(AppState{storage,hosted:true,port,neon:neon::NeonState::new(),wall:wall::DeskWall::new()}))
}

// ============================================================================
// Unit & Integration Tests
// ============================================================================


#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LocalAgentGatewayRequest;
    use uuid::Uuid;

    #[test]
    fn hosted_and_local_use_the_same_workspace_template() {
        let local=workspace_html(false);
        let hosted=workspace_html(true);
        assert!(hosted.contains("data-workspace-host=\"brain\""));
        assert!(hosted.contains("<title>Mosh online — Your AI workspace</title>"));
        assert_eq!(local,hosted.replace("data-workspace-host=\"brain\" ","").replace("<title>Mosh online — Your AI workspace</title>","<title>mosh-desk — Your AI workspace</title>"));
    }

    #[actix_web::test]
    async fn real_ui_route_is_monochrome_and_never_cached() {
        let app = actix_web::test::init_service(App::new().service(serve_ui).service(get_build_info)).await;
        let response = actix_web::test::call_service(&app, actix_web::test::TestRequest::get().uri("/").to_request()).await;
        assert_eq!(response.status(), 200);
        assert!(response.headers().get("Cache-Control").unwrap().to_str().unwrap().contains("no-store"));
        assert_eq!(response.headers().get("X-Mosh-UI-Design").unwrap().to_str().unwrap(), build_info::DESIGN);
        assert_eq!(response.headers().get("X-Mosh-UI-Fingerprint").unwrap().to_str().unwrap(), build_info::UI_FINGERPRINT);
        let body = actix_web::test::read_body(response).await;
        let html = std::str::from_utf8(&body).unwrap();
        assert!(html.contains("home-welcome"));
        assert!(html.contains("Ask mosh anything..."));
        assert!(html.contains("data-theme-choice=\"light\""));
        assert!(html.contains("data-theme-choice=\"dark\""));
        assert!(!html.contains("Local Rust workspace connected to"));
        assert!(!html.contains("#2dd4bf"));
        let info: Value = actix_web::test::call_and_read_body_json(&app, actix_web::test::TestRequest::get().uri("/api/desk/build").to_request()).await;
        assert_eq!(info["ui_fingerprint"], build_info::UI_FINGERPRINT);
        assert_eq!(info["design"], build_info::DESIGN);
    }

    #[tokio::test]
    async fn occupied_port_reports_stale_process_instead_of_claiming_startup() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0_u8; 2048];
            assert!(socket.read(&mut request).await.unwrap() > 0);
            let body = r#"{"service":"mosh-desk","status":"ok"}"#;
            socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).as_bytes()).await.unwrap();
        });
        let error = bind_workspace(port).await.unwrap_err();
        server.await.unwrap();
        assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
        assert!(error.to_string().contains("older mosh-desk"));
        assert!(error.to_string().contains("did NOT start"));
        assert!(error.to_string().contains("Ctrl+C"));
    }

    #[tokio::test]
    async fn full_local_agents_skill_and_memory_flow() {
        let tmp = std::env::temp_dir().join(format!("mosh-desk-test-{}", Uuid::new_v4()));
        let data_dir = tmp.join("data");
        let agents_dir = tmp.join("agents");
        let registry_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|app_dir| app_dir.parent())
            .map(|root| root.join("registry"))
            .expect("repository root");

        let storage = DeskStorage::init(data_dir, agents_dir.clone(), registry_dir.clone())
            .await
            .expect("storage init");
        // Point brain_url to an unused localhost port so tests run fast & offline.
        storage
            .update_config(Some("http://127.0.0.1:9".into()), None, Some("tester".into()))
            .await;

        // 1. Upload a skill file and create a new chat.
        let skill = storage
            .save_skill("shop-theme.md", "# Brand Skill\nUse #2dd4bf teal accents and clean cards.")
            .await;
        let chat = storage.create_chat(String::new(), "New chat").await;
        storage
            .append_memory_turn(
                &chat.id,
                "user",
                "User",
                "Build a small JavaScript HTML shop",
                std::slice::from_ref(&skill.id),
            )
            .await;

        // 2. Plan with brain fallback -> must select `coder`, `ui_builder`, and `qa`.
        let plan = orchestrator::fallback_plan(
            "Build a small JavaScript HTML shop",
            std::slice::from_ref(&skill),
        );
        assert_eq!(plan.mode, "orchestrate");
        let ids: Vec<&str> = plan.agents.iter().map(|a| a.id.as_str()).collect();
        assert!(ids.contains(&"coder"));
        assert!(ids.contains(&"ui_builder"));

        // 3. `/agents` starts empty -> proposal MUST ask permission before downloading!
        let proposal = orchestrator::create_run_proposal(
            &storage,
            &chat.id,
            plan,
            std::slice::from_ref(&skill),
            3000,
        )
        .await;
        assert!(proposal.needs_download_permission);
        assert!(proposal.missing_agents.contains(&"coder".to_string()));
        assert!(proposal.missing_agents.contains(&"ui_builder".to_string()));

        // 4. Calling `/agents` gateway BEFORE permission/download must fail cleanly.
        let unapproved = orchestrator::handle_local_agent_gateway(
            &storage,
            LocalAgentGatewayRequest {
                agent_id: "coder".into(),
                chat_id: chat.id.clone(),
                run_id: Some(proposal.id.clone()),
                phase: "architecture".into(),
                task: "Build shop logic".into(),
                skill_ids: vec![skill.id.clone()],
            },
        )
        .await;
        assert!(unapproved.is_err());

        // 5. After permission, install `coder` and `ui_builder` into `/agents/<id>/`
        //    and run them one by one via `/agents` gateway with skills & saved memory!
        for id in ["coder", "ui_builder"] {
            let (m, _) = registry::download_agent_from_github(
                &agents_dir,
                &registry_dir,
                id,
                "http://127.0.0.1:3000/agents",
            )
            .await
            .expect("install agent");
            assert_eq!(m.gateway, "http://127.0.0.1:3000/agents");
            assert!(registry::is_installed(&agents_dir, id));
        }

        let coder_res = orchestrator::handle_local_agent_gateway(
            &storage,
            LocalAgentGatewayRequest {
                agent_id: "coder".into(),
                chat_id: chat.id.clone(),
                run_id: Some(proposal.id.clone()),
                phase: "architecture+implementation".into(),
                task: "Build modular JS shop state".into(),
                skill_ids: vec![skill.id.clone()],
            },
        )
        .await
        .expect("coder gateway call");
        assert!(coder_res.skills_injected.contains(&"shop-theme.md".to_string()));
        assert!(!coder_res.artifacts.is_empty());

        let ui_res = orchestrator::handle_local_agent_gateway(
            &storage,
            LocalAgentGatewayRequest {
                agent_id: "ui_builder".into(),
                chat_id: chat.id.clone(),
                run_id: Some(proposal.id.clone()),
                phase: "layout_tokens+dom_merge".into(),
                task: "Build merged HTML shop UI".into(),
                skill_ids: vec![skill.id.clone()],
            },
        )
        .await
        .expect("ui_builder gateway call");
        // Second agent receives both user turn + coder's output in saved memory!
        assert!(ui_res.memory_turns_used >= 2);
        assert!(ui_res.artifacts.iter().any(|a| a.lang == "html"));

        let html_ui = ui::index();
        assert!(html_ui.contains("MOSH-DESK"));
        assert!(html_ui.contains("renderIntegrationSvg"));

        let _ = tokio::fs::remove_dir_all(&tmp).await;
    }
}
