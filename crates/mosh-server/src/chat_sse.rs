//! Streaming chat and the session routes it creates.
//!
//! `chat` is the one route that spends money: it resolves the role, claims a daily grant
//! before any provider is called, then streams words back as SSE. It lives apart from
//! `main.rs` because that file has a size ratchet, not because it is independent.
//!
//! Two boundaries meet here. The per-client rate limit (`boundary`, a middleware) bounds how
//! fast anyone can ask; the daily grant bounds how much one owner spends. This file applies
//! the second and must not be the only place the first exists.
//!
//! **The grant belongs to the resolved identity.** When accounts are on, the account resolved by
//! `auth::gate` decides whose grant is spent, and the `x-mosh-account` header is not read at all:
//! trusting it would let a signed-in visitor spend another account's balance, or invent a new
//! owner name per request and never run out. Without accounts (local mode) the desk's
//! `x-mosh-visitor` is the best identity available, and it is scoped to one conversation.

use actix_web::web::Bytes;
use actix_web::{delete, get, post, web, HttpResponse};
use futures_util::StreamExt;
use serde_json::json;

use crate::brain;
use crate::provider_routes;
use crate::quota;
use crate::{provider, AppState, ChatRequest};

/// The account the gate established for this request, if any.
///
/// The gate puts the account-scoped workspace into the request's data container and leaves
/// serialisable state alone on purpose (a bearer token must never be readable as JSON), so the
/// account is re-identified here by its own token. Nothing else is trusted for billing.
pub(crate) async fn resolved_account(req: &actix_web::HttpRequest) -> Option<String> {
    let auth = req.app_data::<web::Data<crate::auth::Auth>>()?;
    auth.identify(req).await.map(|account| account.id)
}

/// The owner string a heavy request is charged to: the resolved account, or — only when there
/// is no account, which is the local account-less mode — the visitor the desk reports.
///
/// One function, because two call sites computing this differently is how a meter and the thing
/// it meters disagree.
pub(crate) async fn chargeable_owner(req: &actix_web::HttpRequest) -> String {
    let visitor = provider_routes::header(req, "x-mosh-visitor")
        .unwrap_or_else(|| "anonymous".to_string());
    quota::owner_for(resolved_account(req).await.as_deref(), &visitor)
}

#[post("/api/chat")]
pub async fn chat(req: actix_web::HttpRequest, body: web::Json<ChatRequest>, state: web::Data<AppState>) -> HttpResponse {
    let user_msg = body.message.trim().to_string();
    if user_msg.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty message" }));
    }
    // An unknown role is a client bug, not something to guess at: silently picking a
    // provider could send heavy work to the wrong account.
    let (role, settings) = match provider_routes::requested_role(&body)
        .and_then(|role| provider_routes::route_chat(&state, role))
    {
        Ok(resolved) => resolved,
        Err(message) => return HttpResponse::BadRequest().json(json!({ "error": message })),
    };

    // Heavy work is metered, and permission comes before any spending. The grant is spent
    // on the attempt rather than on success: a request that fails mid-stream has still
    // reached the provider and been billed.
    if role == provider::Role::Coding {
        let owner = chargeable_owner(&req).await;
        // A plan is a property of the account, never of the request.
        let plan = quota::current_plan();
        match state.meter.claim(&owner, plan).await {
            Ok(decision) if decision.allowed() => {}
            Ok(decision) => {
                let usage = state.meter.status(&owner, plan).await;
                return quota::refusal(decision, usage);
            }
            Err(message) => return sse_error(&message),
        }
    }

    // Resolve (or create) the chat session. A session gives Mosh isolated
    // context — a new session starts clean and never sees another chat's turns.
    let session_id = match &body.session_id {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ => state.db.create_session("New chat").await,
    };

    if !state.db.allowed(&session_id){return HttpResponse::NotFound().json(json!({"error":"Session not found"}));}

    // Build context from THIS session's history only. Always inject the Mosh
    // system prompt first so the model stays in character.
    let prior = state.db.get_messages(&session_id).await;
    let was_empty = prior.is_empty();
    let mut messages = crate::prompts::fit_to_context(vec![brain::ChatMsg {
        role: "system".into(),
        content: crate::prompts::system_prompt(body.mode.as_deref()),
    }]);
    let start = prior.len().saturating_sub(20);
    for m in prior.into_iter().skip(start) {
        messages.push(brain::ChatMsg {
            role: m.role,
            content: m.content,
        });
    }
    state.db.save_message(&session_id, "user", &user_msg).await;
    // Auto-title the session from the first message.
    if was_empty {
        let title: String = user_msg.chars().take(40).collect();
        state.db.rename_session(&session_id, &title).await;
    }
    messages.push(brain::ChatMsg {
        role: "user".into(),
        content: user_msg.clone(),
    });

    // Open the stream on the provider this role resolved to.
    let account = match state.providers.account(role) {
        // Cloned because the response stream outlives this function's borrow of `state`;
        // the pool inside is an `Arc`, so this copies a pointer, not the keys.
        Some(account) => account.clone(),
        None => return sse_error("No provider is configured for this role"),
    };
    let served = match provider::open(&account, &settings, &messages, true).await {
        Ok(served) => served,
        Err(e) => {
            log::error!("chat: provider stream failed: {}", e);
            return sse_error(&e);
        }
    };
    let mut serving = served.model;

    let st = state.clone();
    let sid = session_id.clone();
    let s = async_stream::stream! {
        let mut response = served.response;
        let mut full = String::new();
        let mut failure = None;
        let mut heartbeat = tokio::time::interval(std::time::Duration::from_secs(15));
        for attempt in 0..=brain::MAX_CONTINUATIONS {
            let mut words = brain::word_stream(response).await;
            let mut turn = String::new();
            let mut reason = String::new();
            loop {
                tokio::select! {
                    _ = heartbeat.tick() => {
                        yield Ok::<Bytes, actix_web::Error>(Bytes::from_static(b": keep-alive\n\n"));
                    }
                    event = words.next() => {
                        match event {
                            Some(Ok(brain::StreamEvent::Text(word))) => {
                                full.push_str(&word);
                                turn.push_str(&word);
                                let ev = json!({ "type": "word", "word": word });
                                yield Ok(Bytes::from(format!("data: {}\n\n", ev)));
                            }
                            Some(Ok(brain::StreamEvent::Finished(r))) => { reason = r; break; }
                            Some(Err(err)) => { failure = Some(err); break; }
                            None => break,
                        }
                    }
                }
            }
            if failure.is_some() || reason == "stop" { break; }
            if reason != "length" || attempt == brain::MAX_CONTINUATIONS {
                failure = Some(format!("Response incomplete ({reason}). Your text is preserved; ask Mosh to continue."));
                break;
            }
            messages.push(brain::ChatMsg { role: "assistant".into(), content: turn });
            messages.push(brain::ChatMsg { role: "user".into(), content: brain::CONTINUE_PROMPT.into() });
            // A continuation repeats the transcript with one more long answer in it. Fitting it
            // now is what stops a page that took three continuations from 413-ing on the fourth.
            messages = crate::prompts::fit_to_context(messages);
            // Keep the proxy connection alive while the next model response opens.
            let next = provider::open(&account, &settings, &messages, true);
            tokio::pin!(next);
            let opened = loop {
                tokio::select! {
                    result = &mut next => break result,
                    _ = heartbeat.tick() => {
                        yield Ok(Bytes::from_static(b": keep-alive\n\n"));
                    }
                }
            };
            match opened {
                // A continuation can land on a different model; the label follows the newest
                // answer, which is the one the person is reading.
                Ok(served) => { serving = served.model; response = served.response; }
                Err(err) => { failure = Some(err); break; }
            }
        }
        // Preserve even a partial reply, but never label an interrupted answer done.
        if !full.is_empty() {
            st.db.save_message(&sid, "assistant", &full).await;
        }
        let ev = if let Some(error) = failure {
            json!({ "type": "error", "error": error, "session_id": sid })
        } else {
            json!({ "type": "done", "session_id": sid, "word": "", "model": serving })
        };
        yield Ok(Bytes::from(format!("data: {}\n\n", ev)));
    };

    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .insert_header(("X-Accel-Buffering", "no"))
        .streaming(s)
}

// ---------------------------------------------------------------------------
// Chat sessions — separate, persisted chats so each one keeps its own context.
// (Verified by CI: lint + build + smoke test.)
// ---------------------------------------------------------------------------

/// `POST /api/sessions` — create a new chat session. Returns its id.
#[post("/api/sessions")]
async fn create_session(state: web::Data<AppState>) -> HttpResponse {
    let id = state.db.create_session("New chat").await;
    HttpResponse::Ok().json(json!({ "session_id": id }))
}

/// `GET /api/sessions` — list all chat sessions (most recent first).
#[get("/api/sessions")]
async fn list_sessions(state: web::Data<AppState>) -> HttpResponse {
    let sessions = state.db.list_sessions().await;
    HttpResponse::Ok().json(json!({ "count": sessions.len(), "sessions": sessions }))
}

/// `GET /api/sessions/{id}/messages` — get a session's full message history.
#[get("/api/sessions/{id}/messages")]
async fn session_messages(
    path: web::Path<String>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let id = path.into_inner();
    if !state.db.allowed(&id){return HttpResponse::NotFound().finish();}
    let messages = state.db.get_messages(&id).await;
    HttpResponse::Ok().json(json!({ "session_id": id, "messages": messages }))
}

/// `DELETE /api/sessions/{id}` — delete a session and its messages.
#[delete("/api/sessions/{id}")]
async fn delete_session(path: web::Path<String>, state: web::Data<AppState>) -> HttpResponse {
    let id = path.into_inner();
    if !state.db.allowed(&id){return HttpResponse::NotFound().finish();}
    state.db.delete_session(&id).await;
    HttpResponse::Ok().json(json!({ "deleted": id }))
}

// ---------------------------------------------------------------------------
// Brain Orchestration Planner — decides which local agents + skills a request
// from `mosh-desk` needs, in execution order.
// ---------------------------------------------------------------------------

/// An SSE event carrying only an error, sent with a 200 so the client shows the reason
/// instead of a generic transport failure.
pub fn sse_error(msg: &str) -> HttpResponse {
    let ev = json!({ "type": "error", "error": msg }).to_string();
    let s = futures_util::stream::once(async move {
        Ok::<Bytes, actix_web::Error>(Bytes::from(format!("data: {}\n\n", ev)))
    });
    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .streaming(s)
}

