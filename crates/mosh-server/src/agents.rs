//! Agent roster reporting: which agents exist, which channels are live, and whether the
//! model behind them is reachable.

use serde_json::{json, Value};

use crate::agent;
use crate::tools;
use crate::AppState;

/// Build the agents status block (used by /api/status and /api/agents/status).
pub fn agents_status(state: &AppState) -> Value {
    let wa = state.agent.whatsapp.as_ref();
    json!({
        "support": {
            "name": "Customer Support",
            "channel": "whatsapp",
            "enabled": state.agent.enabled(),
            "phone_number_id": wa.map(|w| w.phone_number_id.clone()),
            "graph_version": wa.map(|w| w.graph_version.clone()),
            "webhook_url": wa.map(|w| w.webhook_url.clone()),
            "webhook_path": "/webhook/whatsapp",
            "conversations": state.agent.conversations.lock().map(|c| c.len()).unwrap_or(0),
        },
        "research": {
            "name": "Research",
            "channel": "brain",
            "enabled": state.research.enabled(),
            "brain_powered": true,
            "model": state.model,
            "queries": state.research.queries(),
            "endpoint": "/api/agents/research",
        },
        "tools": {
            "count": tools::registry().len(),
            "endpoint": "/api/tools",
        },
        "workforce": {
            "count": agent::WORKFORCE.len(),
            "agents": agent::WORKFORCE.iter().map(|a| a.id).collect::<Vec<_>>(),
            "endpoint": "/api/agents",
        }
    })
}

