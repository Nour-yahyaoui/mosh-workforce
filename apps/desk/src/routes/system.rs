//! Standalone desk root UI, health, and build-identification routes.

use actix_web::{get, web, HttpResponse};
use serde_json::json;

use crate::{build_info, registry, ui, AppState};

// ============================================================================
// UI & Health
// ============================================================================

#[get("/")]
pub(crate) async fn serve_ui() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .insert_header(("Cache-Control", "no-store, no-cache, must-revalidate, max-age=0"))
        .insert_header(("Pragma", "no-cache"))
        .insert_header(("X-Mosh-UI-Design", build_info::DESIGN))
        .insert_header(("X-Mosh-UI-Fingerprint", build_info::UI_FINGERPRINT))
        .body(ui::index())
}

#[get("/health")]
pub(crate) async fn health(app: web::Data<AppState>) -> HttpResponse {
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
pub(crate) async fn get_build_info() -> HttpResponse {
    HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(build_info::details())
}

