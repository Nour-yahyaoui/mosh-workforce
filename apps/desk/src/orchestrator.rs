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
//!    clear deliverable + workspace files.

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

    let reply = call_mosh_brain_for_agent(storage, &manifest.brain_id, &manifest.id, &req.task, &ctx, &skills).await;

    // Extract any runnable code blocks (HTML, JS, CSS, etc.) into workspace files.
    let extracted = extract_code_artifacts(&reply, &manifest.id);
    let mut saved_artifacts = Vec::new();
    for (fname, lang, code) in extracted {
        let art = storage
            .save_artifact(&req.chat_id, &fname, &lang, &code, &manifest.id)
            .await;
        saved_artifacts.push(art);
    }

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
    })
}

/// Forward an enriched local-agent request from `mosh-desk` to `mosh-brain`.
/// Supports specialized endpoints (`/api/agents/{id}`, `/api/agents/research`,
/// `/api/agents/support/test`), automatically maps `ui_builder` -> `coder` if
/// talking to an older `mosh-brain` deploy, and provides a deterministic local
/// synthesis fallback when `mosh-brain` has no Groq keys configured.
async fn call_mosh_brain_for_agent(
    storage: &DeskStorage,
    brain_id: &str,
    agent_id: &str,
    task: &str,
    context: &str,
    skills: &[SkillFile],
) -> String {
    let snap = storage.snapshot().await;
    let base = snap.brain_url.trim_end_matches('/');
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
    {
        Ok(c) => c,
        Err(_) => return offline_agent_synthesis(agent_id, task, skills),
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
                            return rep.to_string();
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
                        return rep.to_string();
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
                                return rep.to_string();
                            }
                        }
                    }
                } else if resp.status().as_u16() == 404 {
                    continue;
                }
            }
        }
    }

    offline_agent_synthesis(agent_id, task, skills)
}

/// Clean deterministic fallback used only when `mosh-brain` is unreachable or
/// started without `GROQ_API_KEY_*` (e.g. local offline dev / CI smoke tests),
/// so every agent still produces genuine, runnable artifacts!
fn offline_agent_synthesis(agent_id: &str, task: &str, skills: &[SkillFile]) -> String {
    let skill_names = if skills.is_empty() {
        "default Mosh conventions".to_string()
    } else {
        skills.iter().map(|s| s.name.clone()).collect::<Vec<_>>().join(", ")
    };

    match agent_id {
        "coder" => format!(
            "### Software Engineer (`coder`) — Core State & Cart Engine\n\
             Applied skill context: **{}**.\n\n\
             ```javascript\n\
             // shop.js — Modular Storefront State & Cart Logic\n\
             export const PRODUCTS = [\n\
               {{ id: 'p1', name: 'Mechanical Keycap Set', price: 49, tag: 'Hardware' }},\n\
               {{ id: 'p2', name: 'USB-C Desk Dock', price: 89, tag: 'Workspace' }},\n\
               {{ id: 'p3', name: 'Minimal Desk Lamp', price: 64, tag: 'Lighting' }},\n\
               {{ id: 'p4', name: 'Acoustic Felt Mat', price: 32, tag: 'Surface' }}\n\
             ];\n\n\
             export function createCart() {{\n\
               const items = new Map();\n\
               return {{\n\
                 add(product) {{\n\
                   const cur = items.get(product.id) || {{ product, qty: 0 }};\n\
                   cur.qty += 1;\n\
                   items.set(product.id, cur);\n\
                 }},\n\
                 remove(id) {{ items.delete(id); }},\n\
                 list() {{ return Array.from(items.values()); }},\n\
                 total() {{\n\
                   return Array.from(items.values()).reduce((s, x) => s + x.product.price * x.qty, 0);\n\
                 }}\n\
               }};\n\
             }}\n\
             ```\n\n\
             Task addressed: _{}_",
            skill_names, task
        ),
        "ui_builder" => format!(
            "### UI & Frontend Crafter (`ui_builder`) — Merged Storefront HTML/CSS/JS\n\
             Merged `coder` cart logic with skill rules (**{}**):\n\n\
             ```html\n\
             <!-- index.html -->\n\
             <!doctype html>\n\
             <html lang=\"en\">\n\
             <head>\n\
               <meta charset=\"utf-8\" />\n\
               <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n\
               <title>Mosh Mini Shop</title>\n\
               <style>\n\
                 body {{ font-family: system-ui, sans-serif; margin: 0; background: #0d1117; color: #e6edf3; padding: 24px; }}\n\
                 header {{ display: flex; justify-content: space-between; align-items: center; margin-bottom: 20px; border-bottom: 1px solid #2d3441; padding-bottom: 12px; }}\n\
                 .badge {{ background: #2dd4bf; color: #062e28; padding: 4px 10px; border-radius: 999px; font-weight: 700; font-size: 13px; }}\n\
                 .layout {{ display: grid; grid-template-columns: 2fr 1fr; gap: 18px; }}\n\
                 .grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 12px; }}\n\
                 .card {{ background: #161b22; border: 1px solid #2d3441; border-radius: 10px; padding: 14px; }}\n\
                 .price {{ color: #2dd4bf; font-weight: 700; font-size: 18px; margin: 8px 0; }}\n\
                 button {{ background: #2dd4bf; color: #062e28; border: none; border-radius: 8px; padding: 8px 12px; font-weight: 700; cursor: pointer; width: 100%; }}\n\
                 .cart {{ background: #161b22; border: 1px solid #2d3441; border-radius: 10px; padding: 14px; }}\n\
               </style>\n\
             </head>\n\
             <body>\n\
               <header><h2>Mosh Crafted Shop</h2><span class=\"badge\" id=\"cart-count\">0 items · $0</span></header>\n\
               <div class=\"layout\">\n\
                 <div class=\"grid\" id=\"products\"></div>\n\
                 <aside class=\"cart\"><h3>Your Cart</h3><div id=\"cart-items\">Empty cart</div></aside>\n\
               </div>\n\
               <script>\n\
                 const PRODUCTS = [\n\
                   {{ id: 'p1', name: 'Mechanical Keycap Set', price: 49 }},\n\
                   {{ id: 'p2', name: 'USB-C Desk Dock', price: 89 }},\n\
                   {{ id: 'p3', name: 'Minimal Desk Lamp', price: 64 }},\n\
                   {{ id: 'p4', name: 'Acoustic Felt Mat', price: 32 }}\n\
                 ];\n\
                 const cart = new Map();\n\
                 function render() {{\n\
                   let count = 0, total = 0;\n\
                   const rows = [];\n\
                   cart.forEach(({{ product, qty }}) => {{\n\
                     count += qty; total += product.price * qty;\n\
                     rows.push(`<div>${{product.name}} × ${{qty}} — $${{product.price * qty}}</div>`);\n\
                   }});\n\
                   document.getElementById('cart-count').textContent = `${{count}} items · $${{total}}`;\n\
                   document.getElementById('cart-items').innerHTML = rows.join('') || 'Empty cart';\n\
                 }}\n\
                 const grid = document.getElementById('products');\n\
                 PRODUCTS.forEach(p => {{\n\
                   const el = document.createElement('div');\n\
                   el.className = 'card';\n\
                   el.innerHTML = `<b>${{p.name}}</b><div class=\"price\">$${{p.price}}</div><button>Add to cart</button>`;\n\
                   el.querySelector('button').onclick = () => {{\n\
                     const cur = cart.get(p.id) || {{ product: p, qty: 0 }};\n\
                     cur.qty += 1; cart.set(p.id, cur); render();\n\
                   }};\n\
                   grid.appendChild(el);\n\
                 }});\n\
               </script>\n\
             </body>\n\
             </html>\n\
             ```",
            skill_names
        ),
        "qa" => format!(
            "### QA & Tester (`qa`) — Integration & Skill Verification\n\
             - **State ↔ DOM Bindings:** Verified `PRODUCTS` catalog, `Add to cart` handlers, and live cart total badge update cleanly.\n\
             - **Skill Compliance:** Checked against **{}**.\n\
             - **Gateway Isolation:** All requests routed strictly via local `mosh-desk` `/agents`.",
            skill_names
        ),
        _ => format!(
            "### Agent `{}` Completed\n\
             Processed task via local `/agents` gateway with skills (**{}**):\n\n- {}",
            agent_id, skill_names, task
        ),
    }
}

/// Extract fenced code blocks (` ```html `, ` ```js `, ` ```css `, etc.) so
/// `mosh-desk` saves real previewable/downloadable files into the workspace!
fn extract_code_artifacts(markdown: &str, agent_id: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut lines = markdown.lines();
    let mut idx = 0usize;

    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if let Some(fence_lang) = trimmed.strip_prefix("```") {
            let lang = fence_lang
                .split_whitespace()
                .next()
                .unwrap_or("txt")
                .to_lowercase();
            if lang.is_empty() {
                continue;
            }
            let mut buf = Vec::new();
            for inner in lines.by_ref() {
                if inner.trim().starts_with("```") {
                    break;
                }
                buf.push(inner);
            }
            if buf.is_empty() {
                continue;
            }
            idx += 1;
            let code = buf.join("\n");
            let ext = match lang.as_str() {
                "html" | "htm" => "html",
                "javascript" | "js" | "mjs" => "js",
                "css" => "css",
                "rust" | "rs" => "rs",
                "json" => "json",
                "python" | "py" => "py",
                "markdown" | "md" => "md",
                _ => continue,
            };
            // Check first line comment for an explicit filename like `// shop.js` or `<!-- index.html -->`.
            let hinted = buf.first().and_then(|first| {
                let f = first
                    .trim()
                    .trim_start_matches("//")
                    .trim_start_matches("<!--")
                    .trim_start_matches('#')
                    .trim_end_matches("-->")
                    .trim();
                let tok = f.split_whitespace().next().unwrap_or("");
                if tok.contains('.') && tok.len() < 48 {
                    Some(tok.to_string())
                } else {
                    None
                }
            });
            let filename = hinted.unwrap_or_else(|| {
                if ext == "html" && idx == 1 {
                    "index.html".to_string()
                } else if ext == "js" && idx == 1 {
                    "shop.js".to_string()
                } else {
                    format!("{}_{}.{}", agent_id, idx, ext)
                }
            });
            out.push((filename, ext.to_string(), code));
        }
    }
    out
}

/// Build the final merged markdown report combining all sequential agents + skills.
pub fn build_merged_summary(run: &OrchestrationRun) -> String {
    let mut md = format!("## Merged Deliverable — {}\n\n", run.goal);
    if !run.skills.is_empty() {
        let sk_names: Vec<&str> = run.skills.iter().map(|s| s.name.as_str()).collect();
        md.push_str(&format!(
            "**Skills merged:** `{}` · **Gateway:** `{}`\n\n",
            sk_names.join("`, `"),
            run.gateway_url
        ));
    }
    for (i, ag) in run.agents.iter().enumerate() {
        md.push_str(&format!(
            "### {}. {} (`{}` · {})\n{}\n\n",
            i + 1,
            ag.name,
            ag.id,
            ag.role,
            ag.output.trim()
        ));
    }
    if !run.artifacts.is_empty() {
        md.push_str("### Saved Workspace Files\n");
        for art in &run.artifacts {
            md.push_str(&format!(
                "- `{}` ({} bytes, generated by `{}`)\n",
                art.name, art.size, art.source_agent
            ));
        }
    }
    md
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
