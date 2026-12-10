//! Desk state, account configuration, brain-health, and chat-lifecycle routes.
//! These handlers share workspace state and session setup concerns.

use actix_web::{delete, get, post, web, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{auth, neon, registry, AppState};

#[get("/api/desk/state")]
pub(crate) async fn get_desk_state(app: web::Data<AppState>) -> HttpResponse {
    let mut snap = app.storage.snapshot().await;
    // Whether a token exists, never the token itself: the settings form has to be able to say
    // "saved" without the page holding the secret.
    let token_set = !snap.token.trim().is_empty();
    // The token is a server-side secret in every mode. It used to be returned to the page in
    // local-dev mode, where any script on the page -- or anything that could read the response --
    // could forward it to another origin. The server holds it; the page never sees it.
    snap.token.clear();
    let local_agents = registry::list_local_agents(&app.storage.agents_dir).await;
    let skills = app.storage.list_skills().await;
    let mut body = json!({
        "state": snap,
        "local_agents": local_agents,
        "skills": skills,
    });
    body["state"]["token_set"] = json!(token_set);
    HttpResponse::Ok().json(body)
}

#[derive(Deserialize)]
pub(crate) struct ConfigPatch {
    brain_url: Option<String>,
    token: Option<String>,
    user: Option<String>,
}

#[post("/api/desk/config")]
pub(crate) async fn update_config(app: web::Data<AppState>, body: web::Json<ConfigPatch>) -> HttpResponse {
    let p = body.into_inner();
    if !auth::disabled(){return HttpResponse::Forbidden().json(json!({"error":"Account identity and brain URL are managed by GitHub sign-in and server configuration"}));}
    let token_changed = p.token.as_deref().is_some_and(|t| !t.trim().is_empty());
    let updated = app.storage.update_config(p.brain_url, p.token, p.user).await;
    app.storage
        .record_activity("settings.save", "brain_url", &updated.brain_url)
        .await;
    // Who pointed this desk at which brain, and whether the bridge token was replaced. The token
    // itself is never written: a log that records a secret is a second place to leak it.
    app.storage
        .audit(
            "settings.save",
            crate::storage::Outcome::Allowed,
            &updated.brain_url,
            &format!("bridge token {}", if token_changed { "replaced" } else { "unchanged" }),
        )
        .await;
    HttpResponse::Ok().json(json!({ "ok": true, "state": updated }))
}

/// Where this workspace actually is: on the desk in front of you, or in a cloud instance that a
/// browser can reach from a phone.
///
/// The hosted page asks this instead of guessing from its own hostname, so a local desk served
/// over a tunnel is not mistaken for the cloud and vice versa.
#[get("/api/desk/deployment")]
pub(crate) async fn deployment(app: web::Data<AppState>) -> HttpResponse {
    let cloud = app.hosted;
    HttpResponse::Ok().json(json!({
        "cloud": cloud,
        "agents": if cloud { "cloud" } else { "local" },
        "workspace": if cloud { "persistent server disk" } else { "this computer" },
    }))
}

#[get("/api/desk/brain-health")]
pub(crate) async fn brain_health(app: web::Data<AppState>) -> HttpResponse {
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

// ============================================================================
// Chat Lifecycle
// ============================================================================

#[post("/api/desk/chats")]
pub(crate) async fn create_chat_route(app: web::Data<AppState>) -> HttpResponse {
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
pub(crate) async fn delete_chat_route(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    let chat_id = id.into_inner();
    if !neon::revoke_for_chat(&app,&chat_id).await {
        app.storage
            .audit(
                "chat.delete",
                crate::storage::Outcome::Denied,
                &chat_id,
                "refused: SQL executing in this chat",
            )
            .await;
        return HttpResponse::Conflict().json(json!({"error":"SQL is executing in this chat. Wait for its result before deleting the conversation."}));
    }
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
    // A conversation carries its workspace files and its saved memory. Losing them by accident
    // is the most expensive thing this app can do, so it goes in the record.
    app.storage
        .audit(
            "chat.delete",
            crate::storage::Outcome::Allowed,
            &chat_id,
            "chat, workspace files and local memory deleted",
        )
        .await;
    HttpResponse::Ok().json(json!({ "ok": true }))
}

