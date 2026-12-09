//! The agent and tool endpoints: the workforce roster, a research query, and one call per
//! registered tool.
//!
//! They live here rather than in `main.rs` because they are a finished group with a single
//! dependency — the shared `AppState` — and `main.rs` has a size ratchet it may not grow
//! through. Every path and body is unchanged.

use actix_web::{get, post, web, HttpResponse};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::agent;
use crate::tools;
use crate::AppState;

#[derive(Deserialize)]
struct ResearchRequest {
    topic: String,
    #[serde(default)]
    focus: Option<String>,
    #[serde(default)]
    depth: Option<String>,
}

/// `POST /api/agents/research` — run a research query through the research
/// agent and return a structured report. `focus` and `depth` are optional;
/// `depth` accepts `brief`, `standard` (default), or `deep`.
#[post("/api/agents/research")]
pub async fn research_query(
    body: web::Json<ResearchRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let topic = body.topic.trim().to_string();
    if topic.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty topic" }));
    }
    let focus = body.focus.clone().unwrap_or_default();
    let depth = body
        .depth
        .clone()
        .unwrap_or_else(|| "standard".to_string());

    let report = state.research.research(&state, &topic, &focus, &depth).await;

    HttpResponse::Ok().json(json!({
        "topic": topic,
        "focus": focus,
        "depth": depth,
        "report": report,
    }))
}

/// `GET /api/tools` — list every registered Mosh tool.
#[get("/api/tools")]
pub async fn list_tools() -> HttpResponse {
    let tools = tools::registry();
    let list: Vec<Value> = tools.iter().map(tools::tool_json).collect();
    HttpResponse::Ok().json(json!({
        "count": list.len(),
        "tools": list,
    }))
}

/// `GET /api/agents` — list the full Mosh workforce (support, research, + the
/// brain-powered agent roster).
#[get("/api/agents")]
pub async fn list_agents(state: web::Data<AppState>) -> HttpResponse {
    let wa = state.agent.whatsapp.as_ref();
    let workforce: Vec<Value> = agent::WORKFORCE.iter().map(agent::agent_def_json).collect();
    HttpResponse::Ok().json(json!({
        "count": 2 + agent::WORKFORCE.len(),
        "agents": [
            {
                "id": "support",
                "name": "Customer Support",
                "role": "Communication",
                "description": "Customer support over the WhatsApp Cloud API.",
                "channel": "whatsapp",
                "enabled": state.agent.enabled(),
                "phone_number_id": wa.map(|w| w.phone_number_id.clone()),
            },
            {
                "id": "research",
                "name": "Research",
                "role": "Research",
                "description": "Structured research reports from the Mosh brain.",
                "channel": "brain",
                "enabled": state.research.enabled(),
                "queries": state.research.queries(),
            },
            { "workforce": workforce },
        ]
    }))
}

#[derive(Deserialize)]
struct AgentRunRequest {
    input: String,
    #[serde(default)]
    context: Option<String>,
}

/// `POST /api/agents/{id}` — invoke a brain-powered workforce agent by id and
/// return its reply. Body: `{ "input": "…", "context"?: "…" }`.
#[post("/api/agents/{id}")]
pub async fn run_agent(
    path: web::Path<String>,
    body: web::Json<AgentRunRequest>,
    state: web::Data<AppState>,
) -> HttpResponse {
    let id = path.into_inner();
    let input = body.input.trim().to_string();
    if input.is_empty() {
        return HttpResponse::BadRequest().json(json!({ "error": "empty input" }));
    }
    let context = body.context.clone().unwrap_or_default();

    match agent::workforce_respond(&state, &id, &input, &context).await {
        Ok(reply) => HttpResponse::Ok().json(json!({
            "agent": id,
            "reply": reply,
        })),
        Err(e) => {
            if e.starts_with("unknown agent") {
                HttpResponse::NotFound().json(json!({ "agent": id, "error": e }))
            } else {
                HttpResponse::BadRequest().json(json!({ "agent": id, "error": e }))
            }
        }
    }
}

/// `POST /api/tools/{id}` — invoke a tool by id with a JSON argument object.
#[post("/api/tools/{id}")]
pub async fn run_tool(
    path: web::Path<String>,
    body: web::Json<Value>,
) -> HttpResponse {
    let id = path.into_inner();
    match tools::invoke(&id, &body.0) {
        Ok(result) => HttpResponse::Ok().json(json!({
            "tool": id,
            "result": result,
        })),
        Err(e) => HttpResponse::BadRequest().json(json!({
            "tool": id,
            "error": e,
        })),
    }
}
