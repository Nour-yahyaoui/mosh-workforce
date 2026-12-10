//! Provider administration over HTTP: what is configured, what it can do, and a way to
//! test a key before trusting it with real work.
//!
//! Every response here is safe to show a signed-in user: route names, model ids, slot
//! counts and cooldown state. A key value is never returned, logged or echoed.

use actix_web::{get, post, web, HttpResponse};
use serde::Deserialize;
use serde_json::json;

use crate::model_list::parse_model_ids;
use crate::provider::{ProviderAccount, Role, Settings};
use crate::{AppState, ChatRequest};

/// `GET /api/providers` — the registry as the UI renders it.
#[get("/api/providers")]
pub async fn list_providers(state: web::Data<AppState>) -> HttpResponse {
    HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(json!({
            "roles": state.providers.describe(),
            "hint": "Thinking runs on Groq. Coding is the heavy tier and falls back to thinking \
                     when no Arena key is set.",
        }))
}

#[derive(Deserialize)]
pub struct ProbeRequest {
    /// `thinking` (Groq) or `coding` (Arena).
    pub role: Option<String>,
}

/// `POST /api/providers/test` — ask the provider to list its models with the stored key.
///
/// This is the "try the key before I trust it" button: it spends nothing, proves the key
/// is active, and reports the models the account may actually call.
#[post("/api/providers/test")]
pub async fn test_provider(
    body: web::Json<ProbeRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let role = match Role::parse(body.role.as_deref()) {
        Ok(role) => role,
        Err(message) => return HttpResponse::BadRequest().json(json!({ "error": message })),
    };
    let Some((served_by, account)) = state.providers.route_for(role) else {
        return HttpResponse::ServiceUnavailable().json(json!({
            "error": "No provider is configured for this role.",
            "role": role.id(),
        }));
    };
    let Some(first) = account.pool.keys().first() else {
        return HttpResponse::ServiceUnavailable().json(json!({ "error": "No key stored." }));
    };
    let started = std::time::Instant::now();
    match probe(account, first).await {
        Ok(result) => HttpResponse::Ok()
            .insert_header(("Cache-Control", "no-store"))
            .json(json!({
                "ok": true,
                "requested_role": role.id(),
                "served_by": served_by.id(),
                "provider": account.name,
                "models": result.models,
                "balance": result.balance,
                "elapsed_ms": started.elapsed().as_millis(),
                "note": if served_by != role {
                    "The coding tier is not configured, so this answered on the thinking provider."
                } else {
                    "The key is active. Nothing was charged."
                },
            })),
        Err(message) => HttpResponse::BadGateway()
            .insert_header(("Cache-Control", "no-store"))
            .json(json!({
                "ok": false,
                "requested_role": role.id(),
                "served_by": served_by.id(),
                "provider": account.name,
                "error": message,
            })),
    }
}

/// Pick the settings and account for a chat request, so the streaming handler only has to
/// open the stream. Kept here so `main.rs` does not grow.
pub fn route_chat(state: &AppState, role: Role) -> Result<(Role, Settings), String> {
    let (served_by, _account) = state
        .providers
        .route_for(role)
        .ok_or_else(|| match role {
            Role::Thinking => {
                "No thinking provider is configured (set GROQ_API_KEY).".to_string()
            }
            Role::Coding => {
                "No coding provider is configured (set ARENA_API_KEY).".to_string()
            }
        })?;
    Ok((served_by, Settings::for_role(served_by)))
}

/// The role a chat request asked for. Absent means planning, which is the safe default.
pub fn requested_role(body: &ChatRequest) -> Result<Role, String> {
    Role::parse(body.role.as_deref())
}

/// A provider's own account of itself: available models plus any balance header it sends.
/// Used to confirm a key works before trusting it with real work. Spends nothing.
pub struct Probe {
    pub models: Vec<String>,
    pub balance: Option<String>,
}

async fn probe(account: &ProviderAccount, key: &str) -> Result<Probe, String> {
    let base = account.url.trim_end_matches('/');
    let url = base.trim_end_matches("/chat/completions");
    let response = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .read_timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|_| "Could not initialize the provider probe client".to_string())?
        .get(format!("{url}/models"))
        .bearer_auth(key)
        .header("User-Agent", "mosh-brain")
        .send()
        .await
        .map_err(|_| format!("{} is unreachable", account.name))?;
    let status = response.status();
    if !status.is_success() {
        let hint = match status.as_u16() {
            401 => "the key is invalid or inactive",
            402 => "the account has no credit left, or its balance expired",
            403 => "this key is not allowed to call that endpoint",
            429 => "the account is rate limited; wait for the reset",
            _ => "the provider rejected the request",
        };
        return Err(format!("{} answered HTTP {}: {hint}", account.name, status.as_u16()));
    }
    let balance = response
        .headers()
        .get("x-arena-balance")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|_| format!("{} returned an unreadable model list", account.name))?;
    Ok(Probe { models: parse_model_ids(&body)?, balance })
}

/// `GET /api/quota` — today's heavy-work grant for whoever is asking.
///
/// Never spends anything. The desk shows this as a meter so a user learns the limit from
/// the interface rather than from a refusal.
#[get("/api/quota")]
pub async fn quota_status(
    req: actix_web::HttpRequest,
    state: web::Data<AppState>,
) -> HttpResponse {
    // The meter reads the same identity the spend was charged to, or it reports someone else's
    // remainder: the resolved account first, and the desk's claim only when there is none.
    let owner = crate::chat_sse::chargeable_owner(&req).await;
    let plan = crate::quota::current_plan();
    let status = state.meter.status(&owner, plan).await;
    HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-store"))
        .json(json!({
            "quota": status,
            "note": "Heavy work is metered per day. Planning on the thinking tier is unlimited.",
        }))
}

/// Read one request header as a trimmed string.
pub fn header(req: &actix_web::HttpRequest, name: &str) -> Option<String> {
    req.headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}
