//! Mosh Desk Orchestrator & `/agents` Local Gateway.
//!
//! Architectural flow:
//! 1. User sends a message (+ optional uploaded Skill files) in `mosh-desk`.
//! 2. `mosh-desk` asks `mosh-brain` (`/api/orchestrate/plan`) whether the
//!    request needs specialized agents + skills or plain chat.
//! 3. `mosh-desk` checks `/agents/<id>/manifest.json` locally. If any agent is
//!    missing from `/agents`, `mosh-desk` asks the user for permission before
//!    downloading from GitHub (`Nour-yahyaoui/mosh-workforce`).
//! 4. Upon approval, `mosh-desk` downloads missing agents into `/agents/<id>/`
//!    and runs every agent **one by one**.
//! 5. Each agent has its own working mechanics and **one single position** to
//!    send requests to: `POST http://127.0.0.1:<desk_port>/agents` on `mosh-desk`.
//! 6. `mosh-desk` `/agents` attaches saved local memory + uploaded Skill files
//!    and forwards the request to `mosh-brain`, then merges everything into a
//!    clear deliverable + workspace files. Every runnable block in the answer
//!    becomes a file named after what it is (`artifacts.rs`), not after a chat id.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::models::{
    AgentRunOutput, IntegratedAgentRecord, LocalAgentGatewayRequest,
    LocalAgentGatewayResponse, OrchestrationAgentNode, OrchestrationLog, OrchestrationRun,
    SkillFile, SkillRef,
};
use crate::registry;
use crate::storage::DeskStorage;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrainPlanAgent {
    pub id: String,
    pub name: String,
    pub role: String,
    pub task: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrainPlanResult {
    pub mode: String,
    pub goal: String,
    pub agents: Vec<BrainPlanAgent>,
    pub merge_strategy: String,
}

/// Fallback / local smart planner mirroring `mosh-brain`'s `/api/orchestrate/plan`
/// so `mosh-desk` works seamlessly even against an older `mosh-brain` deploy.
pub fn fallback_plan(msg: &str, skills: &[SkillFile]) -> BrainPlanResult {
    let low = msg.to_lowercase();
    let has_skills = !skills.is_empty();
    let build_intent = [
        "build", "create", "make", "develop", "design", "implement", "integrate",
        "setup", "set up", "shop", "store", "app", "website", "page", "html",
        "javascript", "js", "css", "ui", "agent", "tool", "audit", "pipeline",
        "landing", "dashboard", "calculator", "game", "component",
    ]
    .iter()
    .any(|w| low.contains(w));

    if !build_intent && !has_skills {
        return BrainPlanResult {
            mode: "chat".to_string(),
            goal: msg.to_string(),
            agents: Vec::new(),
            merge_strategy: String::new(),
        };
    }

    let skill_note = if skills.is_empty() {
        String::new()
    } else {
        let names: Vec<&str> = skills.iter().map(|s| s.name.as_str()).collect();
        format!(" Apply uploaded skill file(s): {}.", names.join(", "))
    };

    let mut agents = Vec::new();
    let wants_web_or_shop = [
        "shop", "store", "html", "css", "ui", "page", "website", "frontend", "dashboard", "landing",
    ]
    .iter()
    .any(|w| low.contains(w));
    let wants_code = wants_web_or_shop
        || [
            "javascript", "js", "code", "script", "rust", "python", "api", "function", "app",
            "build", "create", "implement", "make",
        ]
        .iter()
        .any(|w| low.contains(w));

    if has_skills && (low.contains("skill") || low.contains("spec") || low.contains("read")) {
        agents.push(BrainPlanAgent {
            id: "docs".into(),
            name: "Document Intelligence".into(),
            role: "Knowledge".into(),
            task: format!(
                "Read the uploaded skill file(s) and extract concrete design/code rules for: \"{}\".",
                msg
            ),
        });
    }

    if wants_code {
        agents.push(BrainPlanAgent {
            id: "coder".into(),
            name: "Software Engineer".into(),
            role: "Engineering".into(),
            task: format!(
                "Build the clean modular application & state logic (e.g. catalog, cart, actions) for: \"{}\".{}",
                msg, skill_note
            ),
        });
    }

    if wants_web_or_shop {
        agents.push(BrainPlanAgent {
            id: "ui_builder".into(),
            name: "UI & Frontend Crafter".into(),
            role: "Interface".into(),
            task: format!(
                "Design and assemble a complete, self-contained HTML + CSS + JS interface merging the coder's logic for: \"{}\".{}",
                msg, skill_note
            ),
        });
    }

    if low.contains("security") || low.contains("audit") {
        agents.push(BrainPlanAgent {
            id: "security".into(),
            name: "Security Auditor".into(),
            role: "Security".into(),
            task: format!("Audit the implementation for XSS/injection and security best practices: \"{}\".", msg),
        });
    }

    if low.contains("research") || low.contains("study") {
        agents.push(BrainPlanAgent {
            id: "research".into(),
            name: "Research".into(),
            role: "Research".into(),
            task: format!("Compile domain findings and best practices for: \"{}\".", msg),
        });
    }

    if low.contains("analyst") || low.contains("data") || low.contains("metrics") {
        agents.push(BrainPlanAgent {
            id: "analyst".into(),
            name: "Data Analyst".into(),
            role: "Analysis".into(),
            task: format!("Analyze data structures and metrics for: \"{}\".", msg),
        });
    }

    if low.contains("qa") || low.contains("test") || agents.len() >= 2 {
        agents.push(BrainPlanAgent {
            id: "qa".into(),
            name: "QA & Tester".into(),
            role: "Quality".into(),
            task: format!(
                "Verify how all agent outputs and uploaded skills merged together and check edge cases for: \"{}\".",
                msg
            ),
        });
    }

    if agents.is_empty() {
        agents.push(BrainPlanAgent {
            id: "operator".into(),
            name: "Operator".into(),
            role: "Operations".into(),
            task: format!("Execute the request step by step: \"{}\".{}", msg, skill_note),
        });
    }

    let merge_strategy = format!(
        "Run {} specialized agent(s) sequentially through mosh-desk's local `/agents` gateway, injecting saved local memory + {} skill file(s), then merge their code & UI outputs.",
        agents.len(),
        skills.len()
    );

    BrainPlanResult {
        mode: "orchestrate".into(),
        goal: msg.to_string(),
        agents,
        merge_strategy,
    }
}

/// Ask `mosh-brain` (`/api/orchestrate/plan`) what agents + skills this client
/// request needs; falls back cleanly to `fallback_plan` if unreachable or 404.
pub async fn plan_with_brain(
    storage: &DeskStorage,
    chat_id: &str,
    message: &str,
    skills: &[SkillFile],
) -> BrainPlanResult {
    let snap = storage.snapshot().await;
    let mem = storage.load_memory(chat_id).await;
    let mem_summary = if mem.turns.is_empty() {
        String::new()
    } else {
        mem.turns
            .iter()
            .rev()
            .take(5)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|t| format!("{}: {}", t.author, truncate(&t.content, 120)))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let skill_summaries: Vec<Value> = skills
        .iter()
        .map(|s| {
            json!({
                "name": s.name,
                "summary": truncate(&s.content, 300),
            })
        })
        .collect();

    let url = format!("{}/api/orchestrate/plan", snap.brain_url.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .ok();

    if let Some(c) = client {
        let mut req = c.post(&url).json(&json!({
            "message": message,
            "skills": skill_summaries,
            "memory_summary": mem_summary,
        }));
        if !snap.token.is_empty() {
            req = req.header("Authorization", &snap.token);
        }
        if let Ok(resp) = req.send().await {
            if resp.status().is_success() {
                if let Ok(parsed) = resp.json::<BrainPlanResult>().await {
                    if parsed.mode == "chat" || !parsed.agents.is_empty() {
                        return parsed;
                    }
                }
            }
        }
    }

    fallback_plan(message, skills)
}

/// Build an `OrchestrationRun` proposal from a `BrainPlanResult`, checking the
/// local `/agents` directory on disk to see which agents are missing and need
/// GitHub download permission.
pub async fn create_run_proposal(
    storage: &DeskStorage,
    chat_id: &str,
    plan: BrainPlanResult,
    skills: &[SkillFile],
    desk_port: u16,
) -> OrchestrationRun {
    let mem = storage.load_memory(chat_id).await;
    let mut missing = Vec::new();
    let mut nodes = Vec::new();

    for step in plan.agents {
        let installed = registry::is_installed(&storage.agents_dir, &step.id);
        if !installed && !missing.contains(&step.id) {
            missing.push(step.id.clone());
        }
        let cat = registry::lookup_catalog(&step.id);
        let mechanics = cat.map(|c| c.mechanics).unwrap_or_default();
        nodes.push(OrchestrationAgentNode {
            id: step.id,
            name: step.name,
            role: step.role,
            task: step.task,
            installed_before: installed,
            installed_now: installed,
            status: if installed {
                "ready_local".to_string()
            } else {
                "pending".to_string()
            },
            active_phase: String::new(),
            mechanics,
            output: String::new(),
        });
    }

    let skill_refs: Vec<SkillRef> = skills
        .iter()
        .map(|s| SkillRef {
            id: s.id.clone(),
            name: s.name.clone(),
            size: s.size,
        })
        .collect();

    let run = OrchestrationRun {
        id: format!("run-{}", &Uuid::new_v4().to_string()[..8]),
        chat_id: chat_id.to_string(),
        goal: plan.goal,
        merge_strategy: plan.merge_strategy,
        stage: "proposal".to_string(),
        progress: 0,
        needs_download_permission: !missing.is_empty(),
        missing_agents: missing,
        skills: skill_refs,
        memory_turns_count: mem.turns.len(),
        gateway_url: format!("http://127.0.0.1:{}/agents", desk_port),
        agents: nodes,
        logs: Vec::new(),
        artifacts: Vec::new(),
        merged_summary: String::new(),
        answered_agents: 0,
        unanswered_agents: 0,
        created_at: chrono::Utc::now().timestamp_millis(),
    };

    storage.runs.lock().await.insert(run.id.clone(), run.clone());
    {
        let mut st = storage.state.lock().await;
        st.usage.integrations_proposed += 1;
        st.usage.last_active = chrono::Utc::now().timestamp_millis();
    }
    storage
        .record_activity(
            "orchestrate.propose",
            &run.id,
            &format!(
                "{} agent(s), {} missing in /agents",
                run.agents.len(),
                run.missing_agents.len()
            ),
        )
        .await;
    run
}

/// Implementation of `POST /agents` on `mosh-desk`:
/// Every local agent in `/agents/<id>` has ONLY this single local endpoint to
/// call. `mosh-desk` reads `/agents/<id>/manifest.json`, injects saved local
/// memory + uploaded Skill files, queries `mosh-brain`, extracts generated
/// files, updates local memory, and returns the reply.
pub async fn handle_local_agent_gateway(
    storage: &DeskStorage,
    req: LocalAgentGatewayRequest,
) -> Result<LocalAgentGatewayResponse, String> {
    let manifest = registry::read_installed_manifest(&storage.agents_dir, &req.agent_id)
        .await
        .ok_or_else(|| {
            format!(
                "Agent '{}' is not installed in /agents/{} — permission & GitHub download required first.",
                req.agent_id, req.agent_id
            )
        })?;

    if manifest.id == "neon_db" {
        return crate::neon::model_gateway(storage, req).await;
    }

    let mem = storage.load_memory(&req.chat_id).await;
    let mut all_skill_ids = mem.skill_ids.clone();
    for sid in &req.skill_ids {
        if !all_skill_ids.contains(sid) {
            all_skill_ids.push(sid.clone());
        }
    }
    let skills = storage.get_skills_by_ids(&all_skill_ids).await;

    // Build rich context combining:
    // 1. Agent's own working mechanics from `/agents/<id>/manifest.json`
    // 2. Uploaded Skill files
    // 3. Saved local memory (conversation turns + prior agents' outputs in the chain)
    let mut ctx = format!(
        "=== LOCAL AGENT MECHANICS (/agents/{}/manifest.json) ===\nRole: {} ({})\nOutbound Gateway: {}\nWorking Instructions: {}\nPhases:\n",
        manifest.id, manifest.name, manifest.role, manifest.gateway, manifest.system_mechanics
    );
    let mut mechanics_applied = Vec::new();
    for m in &manifest.mechanics {
        mechanics_applied.push(format!("{}: {}", m.phase, m.label));
        ctx.push_str(&format!("- [{}] {}\n", m.phase, m.label));
    }

    if !skills.is_empty() {
        ctx.push_str("\n=== UPLOADED SKILL FILES (MUST HONOR) ===\n");
        for sk in &skills {
            ctx.push_str(&format!(
                "--- Skill: {} ({} bytes) ---\n{}\n\n",
                sk.name,
                sk.size,
                truncate(&sk.content, 6000)
            ));
        }
    }

    if !mem.turns.is_empty() {
        ctx.push_str("\n=== LOCAL SAVED CONVERSATION MEMORY ===\n");
        for t in mem.turns.iter().rev().take(8).collect::<Vec<_>>().into_iter().rev() {
            ctx.push_str(&format!("[{}] {}\n", t.author, truncate(&t.content, 600)));
        }
    }

    if !mem.agent_outputs.is_empty() {
        ctx.push_str("\n=== PRIOR AGENT OUTPUTS IN THIS WORKFLOW (MERGE WITH THESE) ===\n");
        for prev in mem.agent_outputs.iter().rev().take(4).collect::<Vec<_>>().into_iter().rev() {
            ctx.push_str(&format!(
                "--- Output from {} (`{}`) ---\n{}\n\n",
                prev.agent_name,
                prev.agent_id,
                truncate(&prev.output, 7000)
            ));
        }
    }

    // An unfinished page is asked for once more, with the defect named: see [`crate::page_retry`].
    let answer = crate::page_retry::call_agent(storage, &manifest, &req.task, &ctx).await;

    // A stand-in report is not work: it must not reach the chat as an agent's output, and it
    // must never be mined for code. It is returned to the caller to be said plainly, once.
    let reply = match answer {
        Ok(text) => text,
        Err(reason) => {
            // Recorded, but not as this agent's work and with no artifacts: the run log is the
            // right place for "it did not run", the transcript is not.
            storage
                .record_activity(
                    "gateway.agents.unanswered",
                    &manifest.id,
                    &format!("no model answered ({reason:?}); nothing was written"),
                )
                .await;
            let skill_names: Vec<String> = skills.iter().map(|s| s.name.clone()).collect();
            return Ok(LocalAgentGatewayResponse {
                agent_id: manifest.id,
                agent_name: manifest.name,
                gateway: "/agents".to_string(),
                mechanics_applied: Vec::new(),
                skills_injected: skill_names.clone(),
                memory_turns_used: mem.turns.len() + mem.agent_outputs.len(),
                reply: crate::offline::report(&req.task, &skill_names, reason),
                artifacts: Vec::new(),
                answered: false,
            });
        }
    };

    // Any runnable code becomes a named file the person can open and preview.
    let key = req.run_id.clone().unwrap_or_else(|| manifest.id.clone());
    let saved_artifacts =
        crate::artifacts::save_produced(storage, &req.chat_id, &reply, &req.task, &manifest.id, &key)
            .await;

    let memory_turns_used = mem.turns.len() + mem.agent_outputs.len();
    storage
        .append_agent_output(
            &req.chat_id,
            AgentRunOutput {
                agent_id: manifest.id.clone(),
                agent_name: manifest.name.clone(),
                role: manifest.role.clone(),
                mechanics_ran: mechanics_applied.clone(),
                output: reply.clone(),
                ts: chrono::Utc::now().timestamp_millis(),
            },
            &saved_artifacts,
        )
        .await;

    {
        let mut st = storage.state.lock().await;
        st.usage.gateway_calls += 1;
        st.usage.pipeline_steps += mechanics_applied.len() as u64;
        st.usage.last_active = chrono::Utc::now().timestamp_millis();
    }
    storage
        .record_activity(
            "gateway.agents.call",
            &manifest.id,
            &format!(
                "via /agents -> mosh-brain ({} skills, {} mem items)",
                skills.len(),
                memory_turns_used
            ),
        )
        .await;

    Ok(LocalAgentGatewayResponse {
        agent_id: manifest.id,
        agent_name: manifest.name,
        gateway: "/agents".to_string(),
        mechanics_applied,
        skills_injected: skills.into_iter().map(|s| s.name).collect(),
        memory_turns_used,
        reply,
        artifacts: saved_artifacts,
        answered: true,
    })
}

/// What came back from asking `mosh-brain` for one agent's work.
///
/// `Err` is not an exception — it is the ordinary case on a desk with no provider key, and the
/// caller has to say something honest about it. It therefore carries the reason.
type AgentAnswer = Result<String, crate::offline::Reason>;

/// Forward an enriched local-agent request from `mosh-desk` to `mosh-brain`.
///
/// Supports specialized endpoints (`/api/agents/{id}`, `/api/agents/research`,
/// `/api/agents/support/test`) and maps `ui_builder` -> `coder` when talking to an older
/// `mosh-brain` deploy. When no model answers there is no fallback content: see
/// [`crate::offline`] for why the desk stopped inventing one.
pub(crate) async fn call_mosh_brain_for_agent(
    storage: &DeskStorage,
    brain_id: &str,
    task: &str,
    context: &str,
) -> AgentAnswer {
    let snap = storage.snapshot().await;
    let base = snap.brain_url.trim_end_matches('/');
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
    {
        Ok(c) => c,
        Err(_) => return Err(crate::offline::Reason::Unreachable),
    };

    if brain_id == "research" {
        let mut req = client.post(format!("{}/api/agents/research", base)).json(&json!({
            "topic": task,
            "focus": truncate(context, 800),
            "depth": "standard",
        }));
        if !snap.token.is_empty() {
            req = req.header("Authorization", &snap.token);
        }
        if let Ok(resp) = req.send().await {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<Value>().await {
                    if let Some(rep) = v.get("report").and_then(|r| r.as_str()) {
                        if !rep.contains("couldn't complete that research") {
                            return Ok(rep.to_string());
                        }
                    }
                }
            }
        }
    } else if brain_id == "support" {
        let mut req = client
            .post(format!("{}/api/agents/support/test", base))
            .json(&json!({ "message": format!("{}\n\n{}", task, truncate(context, 1200)) }));
        if !snap.token.is_empty() {
            req = req.header("Authorization", &snap.token);
        }
        if let Ok(resp) = req.send().await {
            if resp.status().is_success() {
                if let Ok(v) = resp.json::<Value>().await {
                    if let Some(rep) = v.get("reply").and_then(|r| r.as_str()) {
                        return Ok(rep.to_string());
                    }
                }
            }
        }
    } else {
        // Try primary `brain_id` first, then `coder` if `ui_builder` returns 404
        // on a pre-redeploy `mosh-brain` instance.
        let candidates: Vec<&str> = if brain_id == "ui_builder" {
            vec!["ui_builder", "coder"]
        } else {
            vec![brain_id]
        };

        for cand in candidates {
            let url = format!("{}/api/agents/{}", base, cand);
            let mut req = client.post(&url).json(&json!({
                "input": task,
                "context": context,
            }));
            if !snap.token.is_empty() {
                req = req.header("Authorization", &snap.token);
            }
            if let Ok(resp) = req.send().await {
                if resp.status().is_success() {
                    if let Ok(v) = resp.json::<Value>().await {
                        if let Some(rep) = v.get("reply").and_then(|r| r.as_str()) {
                            if !rep.trim().is_empty() {
                                return Ok(rep.to_string());
                            }
                        }
                    }
                } else if resp.status().as_u16() == 404 {
                    continue;
                }
            }
        }
    }

    Err(crate::offline::Reason::NoModel)
}

/// What the person reads when the run finishes.
///
/// This used to be a lab notebook printed as the answer: "## Merged Deliverable — task", a
/// `Skills merged` line, a `Gateway:` URL, then every agent's raw output under `### 1. Coder
/// (`coder` · implementation)`. That is a record of how the work was done, and it buried the
/// work itself. The summary now opens with what was built, in the words of the agent that built
/// it, and keeps the bookkeeping where it belongs: in the trace, folded away.
pub fn build_merged_summary(run: &OrchestrationRun) -> String {
    let produced: Vec<&str> = run
        .agents
        .iter()
        .map(|a| a.output.trim())
        .filter(|o| !o.is_empty())
        .collect();

    if produced.is_empty() {
        // Nobody answered. `routes/runs.rs` refuses to call that a success; the transcript still
        // needs a sentence rather than a blank page or a spinner that never ends.
        return format!(
            "## Not run yet\n\n**{}** needs a language model, and none answered.\n\n\
             Every agent for this task was skipped and nothing was written to the workspace. \
             Add a provider key under Settings, then run this again.",
            crate::offline::echo_task(&run.goal)
        );
    }
    if produced.len() == 1 {
        return produced[0].to_string();
    }

    // Several agents contributed. Lead with the last one to act -- it saw everyone else's work
    // and is the closest thing to a finished answer -- then list the rest without ceremony.
    let mut md = produced[produced.len() - 1].to_string();
    md.push_str("\n\n");
    for out in &produced[..produced.len() - 1] {
        if !md.contains(out) {
            md.push_str(out);
            md.push_str("\n\n");
        }
    }
    md.trim_end().to_string()
}

pub fn append_run_log(run: &mut OrchestrationRun, id: u64, stage: &str, kind: &str, text: &str) {
    run.logs.push(OrchestrationLog {
        id,
        stage: stage.to_string(),
        kind: kind.to_string(),
        text: text.to_string(),
        ts: chrono::Utc::now().timestamp_millis(),
    });
    if run.logs.len() > 80 {
        let drop = run.logs.len() - 80;
        run.logs.drain(0..drop);
    }
}

pub async fn mark_agents_integrated_in_usage(storage: &DeskStorage, run: &OrchestrationRun) {
    let mut st = storage.state.lock().await;
    let now = chrono::Utc::now().timestamp_millis();
    for ag in &run.agents {
        if !st.usage.agents_integrated.iter().any(|x| x.id == ag.id) {
            st.usage.agents_integrated.insert(
                0,
                IntegratedAgentRecord {
                    id: ag.id.clone(),
                    name: ag.name.clone(),
                    role: ag.role.clone(),
                    description: ag.task.chars().take(120).collect(),
                    ts: now,
                },
            );
        }
    }
    st.usage.agents_integrated.truncate(50);
}

pub fn truncate(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars).collect();
        out.push('…');
        out
    }
}
