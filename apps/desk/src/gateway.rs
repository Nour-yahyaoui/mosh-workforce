//! `/agents` — the single outbound position for every local agent.
//!
//! A local agent may reach the brain through exactly one door, so every call can be
//! checked, logged and attributed in one place instead of wherever an agent happened to
//! open a socket.

use actix_web::{get, post, web, HttpResponse};
use serde_json::json;

use crate::models::LocalAgentGatewayRequest;
use crate::{orchestrator, registry, AppState};

// ============================================================================
// `/agents` — THE SINGLE OUTBOUND POSITION FOR ALL LOCAL AGENTS
// ============================================================================

#[get("/agents")]
pub async fn inspect_agents_gateway(app: web::Data<AppState>) -> HttpResponse {
    let list = registry::list_local_agents(&app.storage.agents_dir).await;
    let installed_count = list.iter().filter(|a| a.installed).count();
    HttpResponse::Ok().json(json!({
        "gateway": "/agents",
        "gateway_url": format!("http://127.0.0.1:{}/agents", app.port),
        "installed_count": installed_count,
        "agents": list,
    }))
}

#[post("/agents")]
pub async fn post_agents_gateway(
    app: web::Data<AppState>,
    body: web::Json<LocalAgentGatewayRequest>,
) -> HttpResponse {
    match orchestrator::handle_local_agent_gateway(&app.storage, body.into_inner()).await {
        Ok(resp) => HttpResponse::Ok().json(resp),
        Err(err) => HttpResponse::BadRequest().json(json!({ "error": err })),
    }
}
