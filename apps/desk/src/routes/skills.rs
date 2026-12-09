//! Skill management and local-agent install/removal routes for the desk workspace.

use actix_web::{delete, get, post, web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

use crate::models::SkillRef;
use crate::{registry, AppState};

#[derive(Deserialize)]
pub(crate) struct UploadSkillBody {
    name: String,
    content: String,
}

#[get("/api/desk/skills")]
pub(crate) async fn list_skills_route(app: web::Data<AppState>) -> HttpResponse {
    HttpResponse::Ok().json(json!({ "skills": app.storage.list_skills().await }))
}

#[post("/api/desk/skills")]
pub(crate) async fn upload_skill_route(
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
pub(crate) async fn delete_skill_route(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    app.storage.delete_skill(&id.into_inner()).await;
    HttpResponse::Ok().json(json!({ "ok": true }))
}

#[post("/api/desk/local-agents/{id}/install")]
pub(crate) async fn install_local_agent(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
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
pub(crate) async fn uninstall_local_agent(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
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

