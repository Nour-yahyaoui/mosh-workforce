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
mod assets_link;
mod naming;
mod workspace_files;
mod file_tree;
mod preview;
mod vendor_assets;
#[cfg(test)]
mod preview_policy_tests;
mod proxies;
mod ui;
mod sse;
mod brain_link;
mod artifact_files;
mod page_quality;
mod page_retry;
mod artifacts;
mod offline;
mod secret;
mod boundary;

use std::path::PathBuf;

use actix_web::web::Bytes;
use actix_web::{web, App, HttpServer};
use serde_json::Value;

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

async fn bind_workspace(bind: &str, port: u16) -> std::io::Result<std::net::TcpListener> {
    match std::net::TcpListener::bind((bind, port)) {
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

    let port = boundary::configured_port();
    let bind = boundary::configured_bind();
    let listener = bind_workspace(&bind, port).await?;
    let (data_dir, agents_dir, registry_dir) = resolve_paths();
    let storage = DeskStorage::init(data_dir.clone(), agents_dir.clone(), registry_dir).await?;

    log::info!("{}", build_info::description());
    log::info!(
        "mosh-desk listening on http://{bind}:{port} (local /agents dir: {}, gateway: http://127.0.0.1:{port}/agents)",
        agents_dir.display()
    );

    let shared = web::Data::new(AppState { storage, hosted:false, port, neon: neon::NeonState::new(), wall: wall::DeskWall::new() });

    // Refuses an unsafe start (a reachable bind with authentication off) before serving anything.
    // One origin, worked out from the bind that was actually opened, is what the boundary allows,
    // what the CSP declares, and what the account gate compares a write's Origin against.
    let origin = boundary::own_origin(&bind, port);
    let boundary = web::Data::new(boundary::from_env(bind.clone(), port, origin.clone())?);

    let auth=web::Data::new(auth::Auth::new(origin.clone())?);
    HttpServer::new(move || {
        App::new()
            .app_data(boundary.clone())
            .app_data(auth.clone())
            .configure(auth::routes)
            .wrap(actix_web::middleware::from_fn(auth::gate))
            // Outermost: every response, including one the gate refuses, carries the security
            // headers, and a flood is stopped before it reaches the gate.
            .wrap(actix_web::middleware::from_fn(boundary::apply))
            .app_data(shared.clone())
            .app_data(web::JsonConfig::default().limit(4 * 1024 * 1024))
            .service(routes::system::serve_ui)
            .service(routes::system::health)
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
        .service(routes::system::get_build_info)
        .configure(project::routes)
        .configure(neon::routes)
        .configure(wall::routes)
        .service(gateway::inspect_agents_gateway)
        .service(gateway::post_agents_gateway)
        .service(routes::workspace::get_desk_state)
        .service(routes::workspace::update_config)
        .service(routes::workspace::brain_health)
        .service(routes::workspace::deployment)
        .service(routes::skills::list_skills_route)
        .service(routes::skills::upload_skill_route)
        .service(routes::skills::delete_skill_route)
        .service(routes::skills::install_local_agent)
        .service(routes::skills::uninstall_local_agent)
        .service(routes::workspace::create_chat_route)
        .service(routes::workspace::delete_chat_route)
        .service(routes::chat::send_chat_message)
        .service(routes::chat::stream_direct_chat)
        .service(routes::runs::execute_run_route)
        .service(routes::runs::cancel_run_route)
        .service(proxies::list_all_files)
        .service(proxies::get_local_file)
        .service(preview::serve)
        .service(preview::serve_flat)
        .service(vendor_assets::serve_mermaid)
        .service(routes::files::materialise_answer)
        .service(routes::files::workspace_tree)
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
#[path = "gateway_flow_tests.rs"]
mod gateway_flow_tests;

#[cfg(test)]
mod tests {
    use super::*;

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
        let app = actix_web::test::init_service(App::new().service(routes::system::serve_ui).service(routes::system::get_build_info)).await;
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
        let error = bind_workspace("127.0.0.1", port).await.unwrap_err();
        server.await.unwrap();
        assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
        assert!(error.to_string().contains("older mosh-desk"));
        assert!(error.to_string().contains("did NOT start"));
        assert!(error.to_string().contains("Ctrl+C"));
    }

    // The end-to-end flow moved to `gateway_flow_tests.rs` to keep this file in budget.
}
