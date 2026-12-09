//! The orchestration planner: one message in, a plan and a set of agents out.
//!
//! `POST /api/orchestrate/plan` asks the thinking tier for a structured plan and falls back
//! to a deterministic heuristic when the model is unavailable, so planning always answers.

use actix_web::{post, web, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::agent;
use crate::brain;
use crate::AppState;

#[derive(Deserialize)]
struct SkillSummaryInput {
    name: String,
    #[serde(default)]
    summary: String,
}

#[derive(Deserialize)]
struct OrchestratePlanRequest {
    message: String,
    #[serde(default)]
    skills: Vec<SkillSummaryInput>,
    #[serde(default)]
    memory_summary: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct PlannedAgentStep {
    id: String,
    name: String,
    role: String,
    task: String,
}

fn heuristic_plan(msg: &str, skills: &[SkillSummaryInput]) -> (String, String, Vec<PlannedAgentStep>, String) {
    let low = msg.to_lowercase();
    let has_skills = !skills.is_empty();
    let build_intent = [
        "build", "create", "make", "develop", "design", "implement", "integrate",
        "setup", "set up", "shop", "store", "app", "website", "page", "html",
        "javascript", "js", "css", "ui", "agent", "tool", "audit", "pipeline",
    ]
    .iter()
    .any(|w| low.contains(w));

    if !build_intent && !has_skills {
        return ("chat".to_string(), msg.to_string(), Vec::new(), String::new());
    }

    let mut steps: Vec<PlannedAgentStep> = Vec::new();
    let skill_note = if skills.is_empty() {
        String::new()
    } else {
        let names: Vec<&str> = skills.iter().map(|s| s.name.as_str()).collect();
        format!(" Apply uploaded skill(s): {}.", names.join(", "))
    };

    let wants_web_or_shop = ["shop", "store", "html", "css", "ui", "page", "website", "frontend", "dashboard", "landing"]
        .iter()
        .any(|w| low.contains(w));
    let wants_code = wants_web_or_shop
        || ["javascript", "js", "code", "script", "rust", "python", "api", "function", "app", "build", "create", "implement"]
            .iter()
            .any(|w| low.contains(w));

    if wants_code {
        steps.push(PlannedAgentStep {
            id: "coder".to_string(),
            name: "Software Engineer".to_string(),
            role: "Engineering".to_string(),
            task: format!(
                "Design the data structures, state management and core application logic for: \"{}\".{}",
                msg, skill_note
            ),
        });
    }

    if wants_web_or_shop {
        steps.push(PlannedAgentStep {
            id: "ui_builder".to_string(),
            name: "UI & Frontend Crafter".to_string(),
            role: "Interface".to_string(),
            task: format!(
                "Craft the responsive HTML/CSS interface and bind interactive controls to the coder agent's logic for: \"{}\".{}",
                msg, skill_note
            ),
        });
    }

    if low.contains("security") || low.contains("audit") || low.contains("secure") {
        steps.push(PlannedAgentStep {
            id: "security".to_string(),
            name: "Security Auditor".to_string(),
            role: "Security".to_string(),
            task: format!("Audit generated code and inputs for vulnerabilities: \"{}\".{}", msg, skill_note),
        });
    }

    if low.contains("research") || low.contains("study") || low.contains("analyze") || low.contains("market") {
        steps.push(PlannedAgentStep {
            id: "analyst".to_string(),
            name: "Data Analyst".to_string(),
            role: "Analysis".to_string(),
            task: format!("Analyze requirements, structure insights and validate assumptions for: \"{}\".{}", msg, skill_note),
        });
    }

    if low.contains("test") || low.contains("qa") || low.contains("verify") || steps.len() >= 2 {
        steps.push(PlannedAgentStep {
            id: "qa".to_string(),
            name: "QA & Tester".to_string(),
            role: "Quality".to_string(),
            task: format!(
                "Verify the merged implementation against the user goal and skill constraints, checking edge cases for: \"{}\".{}",
                msg, skill_note
            ),
        });
    }

    if steps.is_empty() {
        if has_skills {
            steps.push(PlannedAgentStep {
                id: "docs".to_string(),
                name: "Document Intelligence".to_string(),
                role: "Knowledge".to_string(),
                task: format!("Read and extract rules from the uploaded skill files for: \"{}\".", msg),
            });
        }
        steps.push(PlannedAgentStep {
            id: "operator".to_string(),
            name: "Operator".to_string(),
            role: "Operations".to_string(),
            task: format!("Execute the structured workflow step-by-step for: \"{}\".{}", msg, skill_note),
        });
    }

    let merge_strategy = format!(
        "Run {} agent(s) sequentially via local mosh-desk /agents, passing local memory + {} skill(s) into each step and merging artifacts into a unified deliverable.",
        steps.len(),
        skills.len()
    );
    ("orchestrate".to_string(), msg.to_string(), steps, merge_strategy)
}

/// `POST /api/orchestrate/plan` — Mosh Brain inspects the request from
/// `mosh-desk` (plus uploaded skill summaries & local memory) and decides
/// whether to run a multi-agent orchestration plan or direct chat.
#[post("/api/orchestrate/plan")]
pub async fn orchestrate_plan(
    body: web::Json<OrchestratePlanRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let msg = body.message.trim().to_string();
    if msg.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty message" }));
    }

    let (fallback_mode, fallback_goal, fallback_steps, fallback_merge) =
        heuristic_plan(&msg, &body.skills);

    // If chat-only and no skills attached, skip orchestration immediately.
    if fallback_mode == "chat" {
        return HttpResponse::Ok().json(json!({
            "mode": "chat",
            "goal": fallback_goal,
            "agents": [],
            "merge_strategy": "",
        }));
    }

    // Try asking the live Groq brain for a tailored JSON plan; fall back
    // cleanly to `heuristic_plan` if keys are unset or JSON parsing fails.
    let skill_desc = if body.skills.is_empty() {
        "None".to_string()
    } else {
        body.skills
            .iter()
            .map(|s| format!("- {}: {}", s.name, s.summary))
            .collect::<Vec<_>>()
            .join("\n")
    };

    let planner_sys = "You are Mosh Brain's orchestration planner. Given a user request, \
        uploaded skill files, and local memory summary, output STRICT JSON ONLY (no markdown fences) \
        with shape: {\"mode\":\"orchestrate\"|\"chat\",\"goal\":\"short summary\",\
        \"merge_strategy\":\"how outputs merge\",\"agents\":[{\"id\":\"coder|ui_builder|qa|analyst|writer|summarizer|translator|explainer|operator|security|docs\",\
        \"name\":\"Agent Name\",\"role\":\"Role\",\"task\":\"Concrete step instruction\"}]}. \
        Pick 2-3 specialized agents in sequential order when building apps/UIs/code (e.g. coder for JS logic + ui_builder for HTML/CSS UI + qa for verification).";

    let planner_user = format!(
        "User request: {}\nUploaded skills:\n{}\nLocal memory summary:\n{}",
        msg,
        skill_desc,
        if body.memory_summary.trim().is_empty() {
            "None"
        } else {
            body.memory_summary.trim()
        }
    );

    let messages = vec![
        brain::ChatMsg {
            role: "system".into(),
            content: planner_sys.to_string(),
        },
        brain::ChatMsg {
            role: "user".into(),
            content: planner_user,
        },
    ];

    if let Ok(raw) = brain::complete_text(&state, &messages).await {
        let trimmed = raw
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();
        if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
            let mode = parsed
                .get("mode")
                .and_then(|v| v.as_str())
                .unwrap_or(&fallback_mode);
            if mode == "chat" && body.skills.is_empty() {
                return HttpResponse::Ok().json(json!({
                    "mode": "chat",
                    "goal": msg,
                    "agents": [],
                    "merge_strategy": "",
                }));
            }
            if let Some(arr) = parsed.get("agents").and_then(|a| a.as_array()) {
                let mut valid_steps = Vec::new();
                for item in arr {
                    if let Some(id) = item.get("id").and_then(|x| x.as_str()) {
                        if let Some(def) = agent::workforce_get(id) {
                            let task = item
                                .get("task")
                                .and_then(|x| x.as_str())
                                .unwrap_or("Execute assigned step")
                                .to_string();
                            valid_steps.push(PlannedAgentStep {
                                id: def.id.to_string(),
                                name: def.name.to_string(),
                                role: def.role.to_string(),
                                task,
                            });
                        }
                    }
                }
                if !valid_steps.is_empty() {
                    let goal = parsed
                        .get("goal")
                        .and_then(|x| x.as_str())
                        .unwrap_or(&fallback_goal);
                    let merge_strategy = parsed
                        .get("merge_strategy")
                        .and_then(|x| x.as_str())
                        .unwrap_or(&fallback_merge);
                    return HttpResponse::Ok().json(json!({
                        "mode": "orchestrate",
                        "goal": goal,
                        "agents": valid_steps,
                        "merge_strategy": merge_strategy,
                    }));
                }
            }
        }
    }

    HttpResponse::Ok().json(json!({
        "mode": fallback_mode,
        "goal": fallback_goal,
        "agents": fallback_steps,
        "merge_strategy": fallback_merge,
    }))
}
