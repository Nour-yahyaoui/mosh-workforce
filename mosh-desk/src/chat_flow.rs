//! Owns chat streaming and approved run execution as one HTTP flow. These handlers
//! share state and streaming helpers, so keeping them together avoids a brittle split.

use std::convert::Infallible;

use actix_web::web::Bytes;
use actix_web::{post, web, HttpRequest, HttpResponse};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::models::{
    self, ChatMessage, LocalAgentGatewayRequest, LocalAgentGatewayResponse, SkillRef,
};
use crate::storage::DeskStorage;
use crate::{auth, neon, orchestrator, registry, sse, AppState};

#[derive(Deserialize)]
pub(super) struct SendMessageBody {
    message: String,
    #[serde(default)]
    skill_ids: Vec<String>,
}

#[post("/api/desk/chats/{id}/send")]
pub(super) async fn send_chat_message(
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

    // Consult Mosh Brain to decide whether specialized agents + skills are needed.
    let plan = orchestrator::plan_with_brain(&app.storage, &chat_id, &text, &skills).await;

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
pub(super) struct StreamChatBody {
    assistant_msg_id: u64,
    message: String,
    #[serde(default)]
    skill_ids: Vec<String>,
}

#[post("/api/desk/chats/{id}/stream")]
pub(super) async fn stream_direct_chat(
    app: web::Data<AppState>,
    id: web::Path<String>,
    body: web::Json<StreamChatBody>,
) -> HttpResponse {
    let chat_id = id.into_inner();
    let payload = body.into_inner();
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
                let mut req = client
                    .post(format!("{}/api/chat", snap.brain_url.trim_end_matches('/')))
                    .json(&req_json);
                if !snap.token.is_empty() {
                    req = req.header("Authorization", &snap.token);
                }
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
                        let mut decoder = sse::Decoder::default();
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
                                            yield Ok(sse(json!({ "type": "word", "word": word })));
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
                    Ok(resp) => failure = Some(format!("Brain returned HTTP {}", resp.status())),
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
        yield Ok::<Bytes, Infallible>(sse(terminal));
    };

    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .insert_header(("X-Accel-Buffering", "no"))
        .streaming(stream)
}

/// Approve permission -> download missing agents from GitHub into `/agents/<id>`
/// -> execute every agent ONE BY ONE sequentially by sending HTTP `POST` to the
/// ONLY allowed local endpoint (`http://127.0.0.1:{port}/agents`) -> merge!
#[post("/api/desk/runs/{id}/execute")]
pub(super) async fn execute_run_route(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    let run_id = id.into_inner();
    let initial = app.storage.runs.lock().await.get(&run_id).cloned();
    let Some(mut run) = initial else {
        return HttpResponse::NotFound().json(json!({ "error": "run not found" }));
    };

    {
        let mut st = app.storage.state.lock().await;
        st.usage.integrations_approved += 1;
        st.usage.last_active = chrono::Utc::now().timestamp_millis();
    }

    let gateway_url = format!("http://127.0.0.1:{}/agents", app.port);
    let skill_ids: Vec<String> = run.skills.iter().map(|s| s.id.clone()).collect();

    let stream = async_stream::stream! {
        // Helper closure-style macro block to persist `run` in both `runs` map and chat message
        let total_steps = (run.missing_agents.len() + run.agents.len() * 2 + 1).max(1);
        let mut done_steps = 0usize;

        // 1. Download any missing agents from GitHub into `/agents/<id>/` (user just granted permission!)
        if !run.missing_agents.is_empty() {
            run.stage = "downloading".to_string();
            let missing_ids = run.missing_agents.clone();
            for mid in missing_ids {
                for node in &mut run.agents {
                    if node.id == mid {
                        node.status = "downloading".to_string();
                    }
                }
                let lid = app.storage.next_id().await;
                orchestrator::append_run_log(
                    &mut run,
                    lid,
                    "github",
                    "download",
                    &format!("Downloading `{}` from GitHub into /agents/{} …", mid, mid),
                );
                sync_run_to_storage(&app.storage, &run).await;
                yield Ok::<Bytes, Infallible>(sse(json!({ "type": "run", "run": run })));

                match registry::download_agent_from_github(
                    &app.storage.agents_dir,
                    &app.storage.registry_dir,
                    &mid,
                    &gateway_url,
                )
                .await
                {
                    Ok((manifest, src)) => {
                        done_steps += 1;
                        run.progress = ((done_steps * 100) / total_steps).min(95) as u8;
                        for node in &mut run.agents {
                            if node.id == mid {
                                node.installed_now = true;
                                node.status = "ready_local".to_string();
                                node.mechanics = manifest.mechanics.clone();
                            }
                        }
                        let lid2 = app.storage.next_id().await;
                        orchestrator::append_run_log(
                            &mut run,
                            lid2,
                            "install",
                            "ok",
                            &format!(
                                "Installed /agents/{}/manifest.json from {} (gateway pinned to /agents)",
                                mid, src
                            ),
                        );
                        app.storage
                            .record_activity("agent.download", &mid, &format!("installed into /agents/{}", mid))
                            .await;
                    }
                    Err(err) => {
                        run.stage = "error".to_string();
                        let lid_err = app.storage.next_id().await;
                        orchestrator::append_run_log(&mut run, lid_err, "github", "warn", &err);
                        sync_run_to_storage(&app.storage, &run).await;
                        yield Ok::<Bytes, Infallible>(sse(json!({ "type": "run", "run": run })));
                        return;
                    }
                }
                run.missing_agents.retain(|x| x != &mid);
                run.needs_download_permission = !run.missing_agents.is_empty();
                sync_run_to_storage(&app.storage, &run).await;
                yield Ok::<Bytes, Infallible>(sse(json!({ "type": "run", "run": run })));
            }
        }

        // 2. Run each local agent ONE BY ONE sequentially, routing every agent's
        //    execution through the single local `mosh-desk` `POST /agents` endpoint!
        run.stage = "running".to_string();
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(65))
            .build()
            .unwrap_or_default();

        let count = run.agents.len();
        for i in 0..count {
            let ag_id = run.agents[i].id.clone();
            let ag_name = run.agents[i].name.clone();
            let ag_task = run.agents[i].task.clone();
            let phases: Vec<String> = run.agents[i]
                .mechanics
                .iter()
                .map(|m| m.phase.clone())
                .collect();

            run.agents[i].status = "running".to_string();
            run.agents[i].active_phase = phases.first().cloned().unwrap_or_else(|| "execute".into());
            let lid = app.storage.next_id().await;
            orchestrator::append_run_log(
                &mut run,
                lid,
                &ag_id,
                "gateway",
                &format!(
                    "[{}/{}] {} (`/agents/{}`) -> POST {} (+ local memory & {} skill file(s))",
                    i + 1,
                    count,
                    ag_name,
                    ag_id,
                    gateway_url,
                    skill_ids.len()
                ),
            );
            done_steps += 1;
            run.progress = ((done_steps * 100) / total_steps).min(92) as u8;
            sync_run_to_storage(&app.storage, &run).await;
            yield Ok::<Bytes, Infallible>(sse(json!({ "type": "run", "run": run })));

            let gw_req = LocalAgentGatewayRequest {
                agent_id: ag_id.clone(),
                chat_id: run.chat_id.clone(),
                run_id: Some(run.id.clone()),
                phase: phases.join("+"),
                task: ag_task,
                skill_ids: skill_ids.clone(),
            };

            // In account mode invoke the same broker with the authenticated
            // storage context; never make an unauthenticated localhost hop.
            let gw_result: Result<LocalAgentGatewayResponse, String> = if !auth::disabled(){
                orchestrator::handle_local_agent_gateway(&app.storage,gw_req).await
            }else{match http_client.post(&gateway_url).json(&gw_req).send().await{
                Ok(r) if r.status().is_success()=>r.json::<LocalAgentGatewayResponse>().await.map_err(|e|e.to_string()),
                Ok(r)=>Err(format!("POST /agents returned HTTP {}",r.status())),
                Err(_)=>orchestrator::handle_local_agent_gateway(&app.storage,gw_req).await,
            }};

            match gw_result {
                Ok(gw_resp) => {
                    if let Some(last_p) = phases.last() {
                        run.agents[i].active_phase = last_p.clone();
                    }
                    run.agents[i].status = "done".to_string();
                    run.agents[i].output = gw_resp.reply;
                    run.memory_turns_count = gw_resp.memory_turns_used + 1;
                    for art in gw_resp.artifacts {
                        if !run.artifacts.iter().any(|x| x.name == art.name) {
                            run.artifacts.push(art);
                        }
                    }
                    done_steps += 1;
                    run.progress = ((done_steps * 100) / total_steps).min(96) as u8;
                    let lid_done = app.storage.next_id().await;
                    orchestrator::append_run_log(
                        &mut run,
                        lid_done,
                        &ag_id,
                        "ok",
                        &format!(
                            "{} finished ({} mechanics, {} memory items, {} skill(s))",
                            ag_name,
                            gw_resp.mechanics_applied.len(),
                            gw_resp.memory_turns_used,
                            gw_resp.skills_injected.len()
                        ),
                    );
                }
                Err(err) => {
                    run.agents[i].status = "error".to_string();
                    run.stage = "error".to_string();
                    let lid_err = app.storage.next_id().await;
                    orchestrator::append_run_log(&mut run, lid_err, &ag_id, "warn", &err);
                    sync_run_to_storage(&app.storage, &run).await;
                    yield Ok::<Bytes, Infallible>(sse(json!({ "type": "run", "run": run })));
                    return;
                }
            }

            sync_run_to_storage(&app.storage, &run).await;
            yield Ok::<Bytes, Infallible>(sse(json!({ "type": "run", "run": run })));
        }

        // 3. Merge all agent outputs & skills into final deliverable
        run.stage = "merging".to_string();
        let lid_merge = app.storage.next_id().await;
        let merge_msg = format!(
            "Merging {} agent output(s) + {} skill(s) -> {} workspace file(s)",
            run.agents.len(),
            run.skills.len(),
            run.artifacts.len()
        );
        orchestrator::append_run_log(&mut run, lid_merge, "merge", "merge", &merge_msg);
        sync_run_to_storage(&app.storage, &run).await;
        yield Ok::<Bytes, Infallible>(sse(json!({ "type": "run", "run": run })));

        run.merged_summary = orchestrator::build_merged_summary(&run);
        run.stage = "ready".to_string();
        run.progress = 100;
        let lid_ready = app.storage.next_id().await;
        orchestrator::append_run_log(
            &mut run,
            lid_ready,
            "ready",
            "ok",
            "Integration complete — all outputs merged & saved to local workspace.",
        );

        orchestrator::mark_agents_integrated_in_usage(&app.storage, &run).await;
        app.storage
            .append_memory_turn(
                &run.chat_id,
                "assistant",
                "Mosh Desk Merge",
                &orchestrator::truncate(&run.merged_summary, 2000),
                &skill_ids,
            )
            .await;

        sync_run_to_storage(&app.storage, &run).await;
        yield Ok::<Bytes, Infallible>(sse(json!({ "type": "run", "run": run })));
    };

    HttpResponse::Ok()
        .content_type("text/event-stream")
        .insert_header(("Cache-Control", "no-cache"))
        .insert_header(("X-Accel-Buffering", "no"))
        .streaming(stream)
}

async fn sync_run_to_storage(storage: &DeskStorage, run: &models::OrchestrationRun) {
    storage
        .runs
        .lock()
        .await
        .insert(run.id.clone(), run.clone());
    let mut st = storage.state.lock().await;
    if let Some(chat) = st.chats.iter_mut().find(|c| c.id == run.chat_id) {
        for m in &mut chat.messages {
            if m.run.as_ref().is_some_and(|existing| existing.id == run.id) {
                m.run = Some(run.clone());
            }
        }
        chat.updated_at = chrono::Utc::now().timestamp_millis();
    }
    if let Ok(raw) = serde_json::to_string_pretty(&*st) {
        let _ = tokio::fs::write(storage.data_dir.join("state.json"), raw).await;
    }
}

#[post("/api/desk/runs/{id}/cancel")]
pub(super) async fn cancel_run_route(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
    let run_id = id.into_inner();
    let maybe_run = app.storage.runs.lock().await.get(&run_id).cloned();
    let Some(mut run) = maybe_run else {
        return HttpResponse::NotFound().json(json!({ "error": "run not found" }));
    };
    run.stage = "cancelled".to_string();
    let lid = app.storage.next_id().await;
    orchestrator::append_run_log(
        &mut run,
        lid,
        "cancel",
        "warn",
        "Cancelled by user — no agents were downloaded or executed.",
    );
    {
        let mut st = app.storage.state.lock().await;
        st.usage.integrations_cancelled += 1;
    }
    sync_run_to_storage(&app.storage, &run).await;
    app.storage
        .record_activity("orchestrate.cancel", &run.id, "User declined download/execution")
        .await;
    HttpResponse::Ok().json(json!({ "ok": true, "run": run }))
}

// ============================================================================
// Files, Activity, Usage & Server-to-Server Brain Proxies
// ============================================================================

