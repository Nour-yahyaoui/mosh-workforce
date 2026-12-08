//! Files, activity, usage, and the server-to-server brain proxies.
//!
//! Every proxy here forwards the workspace token, never a browser-supplied one, and never
//! returns a provider error body: those can contain prompt text or account identifiers.

use actix_web::{get, post, web, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::orchestrator;
use crate::AppState;

// ============================================================================
// Files, Activity, Usage & Server-to-Server Brain Proxies
// ============================================================================

#[get("/api/desk/all-files")]
pub async fn list_all_files(app: web::Data<AppState>) -> HttpResponse {
    let mut files = app.storage.list_workspace_files().await;
    let snap = app.storage.snapshot().await;
    if let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
    {
        if let Ok(resp) = client
            .get(format!("{}/api/files", snap.brain_url.trim_end_matches('/')))
            .header("Authorization", &snap.token)
            .send()
            .await
        {
            if let Ok(v) = resp.json::<Value>().await {
                if let Some(arr) = v.get("files").and_then(|x| x.as_array()) {
                    for f in arr {
                        if let Some(s) = f.as_str() {
                            files.push(format!("brain:{}", s));
                        }
                    }
                }
            }
        }
    }
    HttpResponse::Ok().json(json!({ "files": files }))
}

#[derive(Deserialize)]
struct LocalFileQuery {
    key: String,
}

#[get("/api/desk/local-file")]
pub async fn get_local_file(
    app: web::Data<AppState>,
    query: web::Query<LocalFileQuery>,
) -> HttpResponse {
    match app.storage.read_local_file(&query.key).await {
        Some((name, content)) => HttpResponse::Ok().json(json!({ "name": name, "content": content })),
        None => HttpResponse::NotFound().json(json!({ "error": "file not found" })),
    }
}

#[post("/api/desk/activity/clear")]
pub async fn clear_activity_route(app: web::Data<AppState>) -> HttpResponse {
    app.storage.clear_activity().await;
    HttpResponse::Ok().json(json!({ "ok": true }))
}

#[post("/api/desk/usage/reset")]
pub async fn reset_usage_route(app: web::Data<AppState>) -> HttpResponse {
    app.storage.reset_usage().await;
    HttpResponse::Ok().json(json!({ "ok": true }))
}

#[get("/api/desk/brain-proxy/status")]
pub async fn brain_proxy_status(app: web::Data<AppState>) -> HttpResponse {
    let snap = app.storage.snapshot().await;
    let url = format!("{}/api/status", snap.brain_url.trim_end_matches('/'));
    if let Ok(c) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
    {
        if let Ok(r) = c.get(url).header("Authorization", &snap.token).send().await {
            if let Ok(v) = r.json::<Value>().await {
                return HttpResponse::Ok().json(v);
            }
        }
    }
    HttpResponse::Ok().json(json!({ "agents": { "support": { "enabled": false }, "research": { "enabled": false, "queries": 0 } } }))
}

/// Today's heavy-work grant, proxied from the brain so the desk needs no second call path.
#[get("/api/desk/brain-proxy/quota")]
pub async fn brain_proxy_quota(app: web::Data<AppState>) -> HttpResponse {
    let snap = app.storage.snapshot().await;
    let url = format!("{}/api/quota", snap.brain_url.trim_end_matches('/'));
    if let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
    {
        let response = client
            .get(url)
            .header("Authorization", &snap.token)
            .header("x-mosh-account", snap.user.as_str())
            .send()
            .await;
        if let Ok(response) = response {
            if let Ok(body) = response.json::<Value>().await {
                return HttpResponse::Ok().json(body);
            }
        }
    }
    HttpResponse::Ok().json(json!({ "quota": Value::Null, "offline": true }))
}

/// Read-only view of which provider serves which role, proxied from the brain.
/// Passes through only the registry's public shape: route names, model ids, slot counts.
#[get("/api/desk/brain-proxy/providers")]
pub async fn brain_proxy_providers(app: web::Data<AppState>) -> HttpResponse {
    let snap = app.storage.snapshot().await;
    let url = format!("{}/api/providers", snap.brain_url.trim_end_matches('/'));
    if let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
    {
        if let Ok(response) = client.get(url).header("Authorization", &snap.token).send().await {
            if let Ok(body) = response.json::<Value>().await {
                return HttpResponse::Ok().json(body);
            }
        }
    }
    HttpResponse::Ok().json(json!({ "roles": { "thinking": [], "coding": [] }, "offline": true }))
}

#[post("/api/desk/brain-proxy/research")]
pub async fn brain_proxy_research(app: web::Data<AppState>, body: web::Json<Value>) -> HttpResponse {
    let snap = app.storage.snapshot().await;
    let payload = body.into_inner();
    let topic = payload
        .get("topic")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let url = format!("{}/api/agents/research", snap.brain_url.trim_end_matches('/'));
    if let Ok(c) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
    {
        if let Ok(r) = c.post(url).header("Authorization", &snap.token).json(&payload).send().await {
            if let Ok(v) = r.json::<Value>().await {
                let rep = v
                    .get("report")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                let mut st = app.storage.state.lock().await;
                st.usage.scenario_tests.insert(
                    0,
                    ScenarioTestRecord {
                        agent: "research".into(),
                        input: topic,
                        reply: orchestrator::truncate(&rep, 200),
                        ts: chrono::Utc::now().timestamp_millis(),
                    },
                );
                st.usage.scenario_tests.truncate(30);
                return HttpResponse::Ok().json(v);
            }
        }
    }
    HttpResponse::BadGateway().json(json!({ "error": "Mosh Brain research endpoint unreachable" }))
}

#[get("/api/desk/brain-proxy/tools")]
pub async fn brain_proxy_tools(app: web::Data<AppState>) -> HttpResponse {
    let snap = app.storage.snapshot().await;
    let url = format!("{}/api/tools", snap.brain_url.trim_end_matches('/'));
    if let Ok(c) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
    {
        if let Ok(r) = c.get(url).header("Authorization", &snap.token).send().await {
            if let Ok(v) = r.json::<Value>().await {
                return HttpResponse::Ok().json(v);
            }
        }
    }
    HttpResponse::Ok().json(json!({ "tools": [] }))
}

#[post("/api/desk/brain-proxy/tools/{id}")]
pub async fn brain_proxy_invoke_tool(
    app: web::Data<AppState>,
    id: web::Path<String>,
    body: web::Json<Value>,
) -> HttpResponse {
    let tool_id = id.into_inner();
    let snap = app.storage.snapshot().await;
    let url = format!(
        "{}/api/tools/{}",
        snap.brain_url.trim_end_matches('/'),
        tool_id
    );
    if let Ok(c) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
    {
        if let Ok(r) = c.post(url).header("Authorization", &snap.token).json(&body.into_inner()).send().await {
            if let Ok(v) = r.json::<Value>().await {
                let mut st = app.storage.state.lock().await;
                if !st.usage.tools_integrated.iter().any(|t| t.id == tool_id) {
                    st.usage.tools_integrated.insert(
                        0,
                        IntegratedToolRecord {
                            id: tool_id.clone(),
                            name: tool_id.clone(),
                            category: "Brain Tool".into(),
                            ts: chrono::Utc::now().timestamp_millis(),
                        },
                    );
                }
                return HttpResponse::Ok().json(v);
            }
        }
    }
    HttpResponse::BadGateway().json(json!({ "error": "Mosh Brain tool endpoint unreachable" }))
}

#[derive(Deserialize)]
pub struct BrainFileQuery {
    name: String,
}

#[get("/api/desk/brain-proxy/file")]
pub async fn brain_proxy_file(
    app: web::Data<AppState>,
    query: web::Query<BrainFileQuery>,
) -> HttpResponse {
    let snap = app.storage.snapshot().await;
    let url = format!("{}/api/file", snap.brain_url.trim_end_matches('/'));
    if let Ok(c) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
    {
        if let Ok(r) = c.get(url).header("Authorization", &snap.token).query(&[("name", &query.name)]).send().await {
            if let Ok(text) = r.text().await {
                return HttpResponse::Ok().json(json!({ "name": query.name, "content": text }));
            }
        }
    }
    HttpResponse::BadGateway().json(json!({ "error": "Mosh Brain file unreachable" }))
}

// ============================================================================
// Main Entrypoint
// ============================================================================

pub async fn bind_workspace(port: u16) -> std::io::Result<std::net::TcpListener> {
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
