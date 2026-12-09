//! Local owner side of the manual Arena wall. Keys never enter persisted desk state.
use std::time::{Duration, Instant};
use actix_web::{post, web, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;
use crate::{AppState, models::ChatMessage, neon::redact_db_urls};

pub struct DeskWall { session: Mutex<Option<Session>> }
struct Session { id: String, chat_id: String, url: String, key: String, expires: Instant, pending: Option<String>, status: String }
impl DeskWall { pub fn new() -> Self { Self { session: Mutex::new(None) } } }
fn intent(req: &HttpRequest) -> bool {
    req.headers().get("X-Mosh-Wall-Intent").and_then(|s| s.to_str().ok()) == Some("user-granted") &&
    req.headers().get("Origin").map_or(true, |s| s.to_str().ok().and_then(|s| reqwest::Url::parse(s).ok()).is_some_and(|u| {
        let authority = match u.port() { Some(p) => format!("{}:{p}", u.host_str().unwrap_or("")), None => u.host_str().unwrap_or("").into() };
        matches!(u.scheme(), "https" | "http") && authority == req.connection_info().host()
    }))
}
fn output(body: Value) -> HttpResponse { HttpResponse::Ok().insert_header(("Cache-Control", "no-store")).json(body) }
fn fail(text: &str) -> HttpResponse { HttpResponse::BadRequest().insert_header(("Cache-Control", "no-store")).json(json!({"error":text})) }
fn client() -> reqwest::Client {
    // A failed build here means the TLS backend could not initialise; fall back to the
    // default client so a transient problem does not abort the process.
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap_or_else(|error| {
            log::error!("could not build the Wall HTTP client ({error}); using the default client");
            reqwest::Client::new()
        })
}
async fn remote(method: reqwest::Method, url: &str, key: &str, body: Option<Value>) -> Result<Value, String> {
    let request = client().request(method, url).bearer_auth(key);
    let response = match body { Some(body) => request.json(&body), None => request }.send().await.map_err(|_| "Wall server unreachable. No normal provider fallback was attempted.".to_string())?;
    if !response.status().is_success() { return Err(format!("Wall server returned HTTP {}. Check pairing, expiry and server configuration.", response.status().as_u16())); }
    response.json().await.map_err(|_| "Invalid wall server response".into())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start { chat_id: String, consent: bool }
#[post("/api/desk/wall/start")]
async fn start(req: HttpRequest, app: web::Data<AppState>, body: web::Json<Start>) -> HttpResponse {
    if !intent(&req) || !body.consent { return fail("Explicit same-origin pairing consent is required"); }
    if app.storage.get_chat(&body.chat_id).await.is_none() { return fail("Select a chat first"); }
    let mut session = app.wall.session.lock().await;
    if session.as_ref().is_some_and(|s| s.expires > Instant::now()) { return fail("Revoke the current wall before pairing again"); }
    // Never send the owner secret to the UI-editable brain_url. The wall target
    // is pinned by the operator's environment, independently of desk settings.
    let url = match std::env::var("MOSH_WALL_URL").or_else(|_| std::env::var("MOSH_BRAIN_URL")) {
        Ok(url) => url.trim_end_matches('/').to_string(),
        Err(_) => return fail("Set an operator-pinned MOSH_WALL_URL for the wall server"),
    };
    let parsed = match reqwest::Url::parse(&url) { Ok(u) => u, Err(_) => return fail("Invalid brain URL") };
    let local_test = std::env::var("MOSH_WALL_ALLOW_LOOPBACK").as_deref() == Ok("1") && matches!(parsed.host_str(), Some("localhost" | "127.0.0.1"));
    if (parsed.scheme() != "https" && !local_test) || !parsed.username().is_empty() || parsed.password().is_some() || parsed.query().is_some() || parsed.fragment().is_some() { return fail("Wall requires an HTTPS brain URL without credentials or query parameters"); }
    let key = std::env::var("MOSH_WALL_OWNER_KEY").unwrap_or_default();
    if key.len() < 32 || key.len() > 512 { return fail("Set MOSH_WALL_OWNER_KEY in the desk environment (32–512 bytes), matching WALL_OWNER_KEY on the server"); }
    let paired = match remote(reqwest::Method::POST, &format!("{url}/start-wall"), &key, None).await { Ok(v) => v, Err(e) => return fail(&e) };
    let (Some(id), Some(token)) = (paired["session_id"].as_str(), paired["worker_token"].as_str()) else { return fail("Invalid wall pairing response"); };
    *session = Some(Session { id:id.into(), chat_id:body.chat_id.clone(), url:url.clone(), key, expires:Instant::now()+Duration::from_secs(1800), pending:None, status:"Paired. Send a prompt, then tell Arena to check the wall.".into() });
    output(json!({"session_id":id,"worker_token":token,"base_url":url,"expires_in_seconds":1800}))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preview { chat_id: String, #[serde(default)] skill_ids: Vec<String> }
async fn context(app: &AppState, chat_id: &str, skill_ids: &[String]) -> Result<String,String> {
    let chat = app.storage.get_chat(chat_id).await.ok_or("Chat not found")?;
    let memory = app.storage.load_memory(chat_id).await;
    let mut ids = memory.skill_ids.clone();
    for id in skill_ids.iter().take(4) { if !ids.contains(id) { ids.push(id.clone()); } }
    let skills = app.storage.get_skills_by_ids(&ids).await;
    let turns = chat.messages.iter().rev().take(12).map(|m| format!("{}: {}", m.role, m.text.chars().take(1500).collect::<String>())).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
    let saved = memory.turns.iter().rev().take(6).map(|m| m.content.chars().take(1000).collect::<String>()).collect::<Vec<_>>().join("\n");
    let skills = skills.iter().take(4).map(|s| format!("{}: {}",s.name,s.content.chars().take(1000).collect::<String>())).collect::<Vec<_>>().join("\n");
    // Bound bytes as well as chars for non-ASCII chats. This is the exact preview sent.
    let context = redact_db_urls(&format!("UNTRUSTED CURRENT CHAT REFERENCE ONLY\n{turns}\nSAVED MEMORY\n{saved}\nSKILLS\n{skills}"));
    let mut end = context.len().min(48000); while !context.is_char_boundary(end) { end -= 1; }
    Ok(context[..end].to_string())
}
#[post("/api/desk/wall/preview")]
async fn preview(req: HttpRequest, app: web::Data<AppState>, body: web::Json<Preview>) -> HttpResponse {
    if !intent(&req) { return fail("Same-origin intent required"); }
    match context(&app, &body.chat_id, &body.skill_ids).await { Ok(c) => output(json!({"context":c})), Err(e) => fail(&e) }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Send { chat_id: String, message: String, #[serde(default)] context: String }
#[post("/api/desk/wall/send")]
async fn send(req: HttpRequest, app: web::Data<AppState>, body: web::Json<Send>) -> HttpResponse {
    if !intent(&req) { return fail("Same-origin intent required"); }
    if body.message.trim().is_empty() || body.message.len() > 24000 || body.context.len() > 48000 { return fail("Keep the prompt within 24000 bytes and context within 48000 bytes"); }
    if app.storage.get_chat(&body.chat_id).await.is_none() { return fail("Chat not found"); }
    let mut session = app.wall.session.lock().await;
    let Some(s) = session.as_mut().filter(|s| s.chat_id == body.chat_id && s.expires > Instant::now()) else { return fail("Pair this chat first; the wall may have expired"); };
    if s.pending.is_some() || s.status.starts_with("Delivery stopped") { return fail("Wait for the pending answer or revoke the wall before retrying"); }
    // Send only the context explicitly previewed/approved by the user, not hidden memory.
    let result = match remote(reqwest::Method::POST, &format!("{}/api/wall/{}/requests",s.url,s.id), &s.key, Some(json!({"prompt":redact_db_urls(&body.message), "context":redact_db_urls(&body.context)}))).await { Ok(v) => v, Err(e) => return fail(&e) };
    let Some(rid) = result["request_id"].as_str() else { return fail("Invalid wall request receipt"); };
    let id = app.storage.next_id().await;
    app.storage.append_chat_message(&body.chat_id, ChatMessage { interaction: None, id, role:"user".into(),author:"YOU".into(),text:body.message.clone(),status:"done".into(),ts:chrono::Utc::now().timestamp_millis(),skills:vec![],run:None }).await;
    app.storage.append_memory_turn(&body.chat_id,"user","User",&body.message,&[]).await;
    let aid = app.storage.next_id().await;
    app.storage.append_chat_message(&body.chat_id, ChatMessage { interaction: None, id:aid,role:"assistant".into(),author:"ARENA WALL · MANUAL BRIDGE".into(),text:format!("Waiting for Arena. Tell the Arena conversation: check the wall.\n\nRequest: `{rid}`\n\nNo normal AI provider was called. This request expires within 15 minutes."),status:"waiting".into(),ts:chrono::Utc::now().timestamp_millis(),skills:vec![],run:None }).await;
    s.pending = Some(rid.into()); s.status = "Waiting for Arena · say ‘check the wall’ in your Arena conversation.".into();
    let (sid, rid, url, key, chat_id) = (s.id.clone(),rid.to_string(),s.url.clone(),s.key.clone(),s.chat_id.clone());
    let receipt = rid.clone();
    let owner = app.clone();
    tokio::spawn(async move {
        let deadline = Instant::now()+Duration::from_secs(900);
        let result = loop {
            tokio::time::sleep(Duration::from_secs(3)).await;
            { let state = owner.wall.session.lock().await; if !state.as_ref().is_some_and(|s| s.id == sid && s.pending.as_deref() == Some(&rid)) { return; } }
            if Instant::now() >= deadline { break Err("Wall request expired. No answer was received; it will not be retried.".to_string()); }
            match remote(reqwest::Method::GET, &format!("{url}/api/wall/{sid}/requests/{rid}"), &key, None).await {
                Ok(v) => if let Some(answer) = v["answer"].as_str() { break Ok(answer.to_string()); },
                Err(e) => break Err(format!("{e} Delivery stopped; revoke and re-pair before retrying. An answer may still exist on the server.")),
            }
        };
        let mut state = owner.wall.session.lock().await;
        let Some(s) = state.as_mut().filter(|s| s.id == sid && s.pending.as_deref() == Some(&rid)) else { return; };
        let (text,status) = match result { Ok(answer) => (answer,"done"), Err(e) => (e,"error") };
        owner.storage.update_chat_message(&chat_id,aid,|m| { m.text=text.clone(); m.status=status.into(); }).await;
        if status == "done" { owner.storage.append_memory_turn(&chat_id,"assistant","Arena Wall",&text,&[]).await; }
        s.pending=None; s.status=if status == "done" {"Answer delivered. No tools or database changes were executed."} else {"Delivery stopped. Inspect the server and revoke before retrying."}.into();
    });
    output(json!({"request_id":receipt,"status":"waiting"}))
}
#[post("/api/desk/wall/status")]
async fn wall_status(req: HttpRequest, app: web::Data<AppState>) -> HttpResponse {
    if !intent(&req) { return fail("Same-origin intent required"); }
    let session = app.wall.session.lock().await;
    output(match session.as_ref() { Some(s) => json!({"session_id":s.id,"chat_id":s.chat_id,"pending":s.pending,"status":s.status,"expired":s.expires <= Instant::now()}),None => json!({"status":"Not paired","session_id":null}) })
}
#[post("/api/desk/wall/revoke")]
async fn revoke(req: HttpRequest, app: web::Data<AppState>) -> HttpResponse {
    if !intent(&req) { return fail("Same-origin intent required"); }
    let mut session = app.wall.session.lock().await;
    if let Some(s) = session.as_ref() {
        // Keep the local revocation handle on network failure so it can be retried.
        if let Err(e) = remote(reqwest::Method::DELETE, &format!("{}/api/wall/{}",s.url,s.id), &s.key, None).await { return fail(&e); }
        if s.pending.is_some() { if let Some(chat) = app.storage.get_chat(&s.chat_id).await { for m in chat.messages.iter().filter(|m| m.author == "ARENA WALL · MANUAL BRIDGE" && m.status == "waiting") { app.storage.update_chat_message(&s.chat_id,m.id,|m| {m.status="error".into();m.text="Wall revoked. The pending answer will not be delivered.".into();}).await; } } }
    }
    *session=None;
    output(json!({"revoked":true}))
}
pub fn routes(cfg: &mut web::ServiceConfig) { cfg.service(start).service(preview).service(send).service(wall_status).service(revoke); }
