//! Approved orchestration execution and cancellation handlers, plus their shared
//! persistence helper, kept together as one run lifecycle.

use std::convert::Infallible;

use actix_web::web::Bytes;
use actix_web::{post, web, HttpResponse};
use serde_json::json;

use crate::models::{self, LocalAgentGatewayRequest, LocalAgentGatewayResponse};
use crate::storage::{DeskStorage, Outcome};
use crate::{auth, orchestrator, registry, AppState};

/// Approve permission -> download missing agents from GitHub into `/agents/<id>`
/// -> execute every agent ONE BY ONE sequentially by sending HTTP `POST` to the
/// ONLY allowed local endpoint (`http://127.0.0.1:{port}/agents`) -> merge!
#[post("/api/desk/runs/{id}/execute")]
pub(crate) async fn execute_run_route(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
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
                yield Ok::<Bytes, Infallible>(crate::sse(json!({ "type": "run", "run": run })));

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
                        yield Ok::<Bytes, Infallible>(crate::sse(json!({ "type": "run", "run": run })));
                        return;
                    }
                }
                run.missing_agents.retain(|x| x != &mid);
                run.needs_download_permission = !run.missing_agents.is_empty();
                sync_run_to_storage(&app.storage, &run).await;
                yield Ok::<Bytes, Infallible>(crate::sse(json!({ "type": "run", "run": run })));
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
            yield Ok::<Bytes, Infallible>(crate::sse(json!({ "type": "run", "run": run })));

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
                    // "done" only when a model actually worked. An unanswered step keeps its
                    // stand-in report out of the merge and its status out of the success column.
                    run.agents[i].status = if gw_resp.answered {
                        run.answered_agents += 1;
                        "done".to_string()
                    } else {
                        run.unanswered_agents += 1;
                        "skipped".to_string()
                    };
                    if gw_resp.answered {
                        run.agents[i].output = gw_resp.reply;
                    }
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
                        &if gw_resp.answered {
                            format!(
                                "{} finished ({} mechanics, {} memory items, {} skill(s))",
                                ag_name,
                                gw_resp.mechanics_applied.len(),
                                gw_resp.memory_turns_used,
                                gw_resp.skills_injected.len()
                            )
                        } else {
                            format!("{} did not run — no model answered", ag_name)
                        },
                    );
                }
                Err(err) => {
                    run.agents[i].status = "error".to_string();
                    run.stage = "error".to_string();
                    app.storage
                        .audit(
                            "agent.run",
                            Outcome::Failed,
                            &ag_id,
                            &err,
                        )
                        .await;
                    let lid_err = app.storage.next_id().await;
                    orchestrator::append_run_log(&mut run, lid_err, &ag_id, "warn", &err);
                    sync_run_to_storage(&app.storage, &run).await;
                    yield Ok::<Bytes, Infallible>(crate::sse(json!({ "type": "run", "run": run })));
                    return;
                }
            }

            sync_run_to_storage(&app.storage, &run).await;
            yield Ok::<Bytes, Infallible>(crate::sse(json!({ "type": "run", "run": run })));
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
        yield Ok::<Bytes, Infallible>(crate::sse(json!({ "type": "run", "run": run })));

        // The stage is set first, because the summary is allowed to say "this is not ready" and
        // has to see the truth to say it.
        run.stage = "ready".to_string();
        run.merged_summary = orchestrator::build_merged_summary(&run);
        // The summary is the run's message. It was built, logged and remembered but never put
        // into the transcript, so the transcript fell back to the person's own prompt and the
        // run read as though it had answered by repeating the question.
        for chat in app.storage.state.lock().await.chats.iter_mut() {
            if chat.id != run.chat_id {
                continue;
            }
            for m in &mut chat.messages {
                if m.run.as_ref().is_some_and(|existing| existing.id == run.id) {
                    m.text = run.merged_summary.clone();
                }
            }
        }
        run.progress = 100;
        let lid_ready = app.storage.next_id().await;
        let nothing_ran = run.answered_agents == 0;
        orchestrator::append_run_log(
            &mut run,
            lid_ready,
            "ready",
            if nothing_ran { "warn" } else { "ok" },
            if nothing_ran {
                "No agent reached a model. Nothing was merged and nothing was saved."
            } else {
                "Integration complete — all outputs merged & saved to local workspace."
            },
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
        yield Ok::<Bytes, Infallible>(crate::sse(json!({ "type": "run", "run": run })));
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
pub(crate) async fn cancel_run_route(app: web::Data<AppState>, id: web::Path<String>) -> HttpResponse {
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

