//! Channel routes: the WhatsApp support agent, its test endpoint, research queries, and
//! the agent roster. Split out of `main.rs` so the route list there stays readable.

use actix_web::{get, post, web, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::agent;
use crate::{brain, AppState};

// ---------------------------------------------------------------------------
// Customer Support Agent — WhatsApp Cloud API
// ---------------------------------------------------------------------------

/// `GET /webhook/whatsapp` — verify the webhook subscription handshake.
#[get("/webhook/whatsapp")]
pub async fn whatsapp_verify(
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
pub async fn whatsapp_webhook(body: web::Bytes, state: web::Data<AppState>) -> HttpResponse {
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
pub async fn support_test(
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
