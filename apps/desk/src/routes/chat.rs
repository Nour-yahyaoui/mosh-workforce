//! Chat-send and direct SSE streaming handlers, kept together because both update
//! the same local chat state and stream protocol.

use std::convert::Infallible;

use actix_web::web::Bytes;
use actix_web::{post, web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::models::{ChatMessage, SkillRef};
use crate::{brain_link, neon, orchestrator, AppState};

#[derive(Deserialize)]
pub(crate) struct SendMessageBody {
    message: String,
    #[serde(default)]
    skill_ids: Vec<String>,
    /// `plan` (the default) answers in words. `build` may plan agents and ask permission to run
    /// them. The two are separate on purpose: a person asking what a landing page should contain
    /// wants a reply, not a download prompt, and the previous behaviour could not tell them apart.
    #[serde(default)]
    mode: Option<String>,
}

/// `build` is the only mode that may turn into a multi-agent run. In `plan` the desk answers with
/// text, full stop: the request was for a plan, and an agent proposal is not one. A question that
/// sounds like a brief ("design me a landing page") is exactly what the old behaviour got wrong, so
/// the mode decides, not the wording.
///
/// A client that sends no mode is an older client, and silence cannot mean "build": nobody should
/// get a download prompt because a tab is out of date. Everything except the exact word is plan.
fn is_build(mode: Option<&str>) -> bool {
    matches!(mode.map(str::trim), Some(m) if m.eq_ignore_ascii_case("build"))
}

/// The plan-mode result: no agents, no goal to merge, nothing to download. The model answers.
fn answer_in_words(text: &str) -> orchestrator::BrainPlanResult {
    orchestrator::BrainPlanResult {
        mode: "chat".to_string(),
        goal: text.to_string(),
        agents: Vec::new(),
        merge_strategy: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_explicit_build_becomes_an_agent_run() {
        assert!(is_build(Some("build")));
        assert!(is_build(Some(" Build ")));
        assert!(!is_build(Some("plan")));
        // The dangerous default: an old client, or a typo, must never start a download.
        assert!(!is_build(None));
        assert!(!is_build(Some("")));
        assert!(!is_build(Some("builder")));
        assert!(!is_build(Some("orchestrate")));
    }

    #[test]
    fn plan_mode_plans_nothing() {
        let plan = answer_in_words("design me a landing page");
        assert_eq!(plan.mode, "chat");
        assert!(plan.agents.is_empty(), "a plan answers in words, not files");
        assert_eq!(plan.goal, "design me a landing page");
    }
}

#[post("/api/desk/chats/{id}/send")]
pub(crate) async fn send_chat_message(
    req: HttpRequest,
    app: web::Data<AppState>,
    id: web::Path<String>,
    body: web::Json<SendMessageBody>,
) -> HttpResponse {
    let chat_id = id.into_inner();
    let payload = body.into_inner();
    let text = payload.message.trim().to_string();
    if text.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "message required" }));
    }
    if neon::redact_db_urls(&text) != text { return HttpResponse::BadRequest().json(json!({"error":"Never paste a database connection string into chat. Use the private Neon connection prompt."})); }

    if app.storage.get_chat(&chat_id).await.is_none() {
        return HttpResponse::NotFound().json(json!({ "error": "chat not found" }));
    }

    let skills = app.storage.get_skills_by_ids(&payload.skill_ids).await;
    let skill_refs: Vec<SkillRef> = skills
        .iter()
        .map(|s| SkillRef {
            id: s.id.clone(),
            name: s.name.clone(),
            size: s.size,
        })
        .collect();

    let user_msg_id = app.storage.next_id().await;
    let now = chrono::Utc::now().timestamp_millis();
    app.storage
        .append_chat_message(
            &chat_id,
            ChatMessage { interaction: None,
                id: user_msg_id,
                role: "user".to_string(),
                author: "YOU".to_string(),
                text: text.clone(),
                status: "done".to_string(),
                ts: now,
                skills: skill_refs,
                run: None,
            },
        )
        .await;

    app.storage
        .append_memory_turn(&chat_id, "user", "User", &text, &payload.skill_ids)
        .await;

    {
        let mut st = app.storage.state.lock().await;
        st.usage.chats_sent += 1;
        st.usage.last_active = now;
    }

    if neon::looks_like_request(&text) || neon::active_chat(&app,&chat_id).await {
        return neon::chat_turn(&req,&app,&chat_id,&text).await;
    }

    let plan = if is_build(payload.mode.as_deref()) {
        orchestrator::plan_with_brain(&app.storage, &chat_id, &text, &skills).await
    } else {
        answer_in_words(&text)
    };

    if plan.mode == "orchestrate" && !plan.agents.is_empty() {
        let run = orchestrator::create_run_proposal(
            &app.storage,
            &chat_id,
            plan,
            &skills,
            app.port,
        )
        .await;
        let run_msg_id = app.storage.next_id().await;
        app.storage
            .append_chat_message(
                &chat_id,
                ChatMessage { interaction: None,
                    id: run_msg_id,
                    role: "assistant".to_string(),
                    author: "MOSH-DESK · ORCHESTRATOR".to_string(),
                    text: String::new(),
                    status: "done".to_string(),
                    ts: chrono::Utc::now().timestamp_millis(),
                    skills: Vec::new(),
                    run: Some(run.clone()),
                },
            )
            .await;

        let chat = app.storage.get_chat(&chat_id).await;
        return HttpResponse::Ok().json(json!({
            "mode": "orchestrate",
            "run": run,
            "chat": chat,
        }));
    }

    // Conversational mode: create streaming assistant placeholder.
    let asst_msg_id = app.storage.next_id().await;
    app.storage
        .append_chat_message(
            &chat_id,
            ChatMessage { interaction: None,
                id: asst_msg_id,
                role: "assistant".to_string(),
                author: "MOSH BRAIN".to_string(),
                text: String::new(),
                status: "streaming".to_string(),
                ts: chrono::Utc::now().timestamp_millis(),
                skills: Vec::new(),
                run: None,
            },
        )
        .await;

    let chat = app.storage.get_chat(&chat_id).await;
    HttpResponse::Ok().json(json!({
        "mode": "chat",
        "assistant_msg_id": asst_msg_id,
        "chat": chat,
    }))
}

#[derive(Deserialize)]
pub(crate) struct StreamChatBody {
    assistant_msg_id: u64,
    message: String,
    #[serde(default)]
    skill_ids: Vec<String>,
    /// `thinking` (default) or `coding`. Heavy work is metered per day.
    #[serde(default)]
    role: Option<String>,
    /// `plan` or `build`, forwarded to the brain so it knows whether to answer or to propose.
    /// Absent means build, which is what an older desk means by sending nothing.
    #[serde(default)]
    mode: Option<String>,
}

#[post("/api/desk/chats/{id}/stream")]
pub(crate) async fn stream_direct_chat(
    app: web::Data<AppState>,
    id: web::Path<String>,
    body: web::Json<StreamChatBody>,
) -> HttpResponse {
    let chat_id = id.into_inner();
    let payload = body.into_inner();
    let role = payload.role.clone();
    let mode = payload.mode.clone();
    let snap = app.storage.snapshot().await;
    let chat = app.storage.get_chat(&chat_id).await;
    let mem = app.storage.load_memory(&chat_id).await;
    let skills = app.storage.get_skills_by_ids(&payload.skill_ids).await;

    // Enrich prompt with local memory + uploaded skills when present.
    let mut enriched = String::new();
    if !skills.is_empty() {
        enriched.push_str("[Uploaded Skills]\n");
        for sk in &skills {
            enriched.push_str(&format!("--- {} ---\n{}\n", sk.name, orchestrator::truncate(&sk.content, 3000)));
        }
        enriched.push('\n');
    }
    if mem.turns.len() > 1 {
        enriched.push_str("[Recent Local Memory]\n");
        for t in mem.turns.iter().rev().skip(1).take(4).collect::<Vec<_>>().into_iter().rev() {
            enriched.push_str(&format!("{}: {}\n", t.author, orchestrator::truncate(&t.content, 260)));
        }
        enriched.push('\n');
    }
    enriched.push_str(&payload.message);

    let remote_session_id = chat
        .and_then(|c| if c.session_id.is_empty() { None } else { Some(c.session_id) });

    let stream = async_stream::stream! {
        let mut full = String::new();
        let mut completed = false;
        let mut failure = None;
        let mut heartbeat = tokio::time::interval(std::time::Duration::from_secs(15));

        let client = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(15))
            // Idle timeout, NOT a 60-second cap on the entire long answer.
            .read_timeout(std::time::Duration::from_secs(90))
            .build();
        match client {
            Ok(client) => {
                let mut req_json = json!({ "message": enriched });
                if let Some(sid) = &remote_session_id {
                    req_json["session_id"] = json!(sid);
                }
                if let Some(role) = &role {
                    req_json["role"] = json!(role);
                }
                if let Some(mode) = &mode {
                    req_json["mode"] = json!(mode);
                }
                let mut req = client
                    .post(format!("{}/api/chat", snap.brain_url.trim_end_matches('/')))
                    .json(&req_json);
                if !snap.token.is_empty() {
                    req = req.header("Authorization", &snap.token);
                }
                // Who this grant belongs to; a hosted desk meters per conversation.
                req = brain_link::with_owner(req, app.hosted, &snap.user, &chat_id);
                let send = req.send();
                tokio::pin!(send);
                let response = loop {
                    tokio::select! {
                        result = &mut send => break result,
                        _ = heartbeat.tick() => {
                            yield Ok::<Bytes, Infallible>(Bytes::from_static(b": keep-alive\n\n"));
                        }
                    }
                };
                match response {
                    Ok(resp) if resp.status().is_success() => {
                        let mut chunks = resp.bytes_stream();
                        let mut decoder = crate::sse::Decoder::default();
                        'upstream: loop {
                            let chunk = tokio::select! {
                                chunk = chunks.next() => chunk,
                                _ = heartbeat.tick() => {
                                    yield Ok(Bytes::from_static(b": keep-alive\n\n"));
                                    continue;
                                }
                            };
                            let eof = chunk.is_none();
                            let events = match chunk {
                                Some(Ok(bytes)) => decoder.push(&bytes),
                                Some(Err(err)) => Err(format!("Brain response interrupted: {err}")),
                                None => decoder.finish(),
                            };
                            let events = match events {
                                Ok(events) => events,
                                Err(err) => { failure = Some(err); break; }
                            };
                            for data in events {
                                let ev: Value = match serde_json::from_str(&data) {
                                    Ok(ev) => ev,
                                    Err(err) => { failure = Some(format!("Invalid brain event: {err}")); break 'upstream; }
                                };
                                if let Some(sid) = ev.get("session_id").and_then(Value::as_str) {
                                    app.storage.set_chat_session_id(&chat_id, sid).await;
                                }
                                match ev.get("type").and_then(Value::as_str) {
                                    Some("word") => {
                                        if let Some(word) = ev.get("word").and_then(Value::as_str) {
                                            full.push_str(word);
                                            yield Ok(crate::sse(json!({ "type": "word", "word": word })));
                                        }
                                    }
                                    Some("done") => { completed = true; break 'upstream; }
                                    Some("error") => {
                                        failure = Some(ev.get("error").and_then(Value::as_str)
                                            .unwrap_or("Brain stream failed").to_string());
                                        break 'upstream;
                                    }
                                    _ => {}
                                }
                            }
                            if eof { break; }
                        }
                    }
                    Ok(resp) => failure = Some(brain_link::forward(resp).await),
                    Err(err) => failure = Some(format!("Could not reach brain: {err}")),
                }
            }
            Err(err) => failure = Some(err.to_string()),
        }
        if !completed && failure.is_none() {
            failure = Some("Brain connection closed before completion. Your partial answer is preserved; ask Mosh to continue.".into());
        }
        let status = if failure.is_some() { "error" } else { "done" };
        // Keep the partial answer and append a visible explanation instead of
        // replacing it with a canned local response or silently declaring success.
        if let Some(error) = &failure {
            full.push_str(&format!("\n\n⚠ {error}"));
        }

        let words_count = full.split_whitespace().count() as u64;
        {
            let mut st = app.storage.state.lock().await;
            st.usage.words_received += words_count;
            st.usage.last_active = chrono::Utc::now().timestamp_millis();
        }
        app.storage
            .update_chat_message(&chat_id, payload.assistant_msg_id, |m| {
                m.text = full.clone();
                m.status = status.to_string();
            })
            .await;
        app.storage
            .append_memory_turn(&chat_id, "assistant", "Mosh Brain", &full, &[])
            .await;
        let terminal = match failure {
            Some(error) => json!({ "type": "error", "error": error }),
            None => json!({ "type": "done" }),
        };
        yield Ok::<Bytes, Infallible>(crate::sse(terminal));
    };

    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .insert_header(("X-Accel-Buffering", "no"))
        .streaming(stream)
}

