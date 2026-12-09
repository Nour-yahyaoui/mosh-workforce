//! Strongly-typed data models for `mosh-desk`:
//! local `/agents` manifests, uploaded skills, local per-chat memory,
//! sequential orchestration runs, persisted chats, activity & usage.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentMechanic {
    pub phase: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentManifest {
    pub id: String,
    pub brain_id: String,
    pub name: String,
    pub role: String,
    pub version: String,
    pub description: String,
    /// Single outbound gateway local agents are permitted to call (`/agents`).
    pub gateway: String,
    pub mechanics: Vec<AgentMechanic>,
    pub system_mechanics: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalAgentInfo {
    pub manifest: AgentManifest,
    pub installed: bool,
    pub local_path: String,
    pub github_source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillFile {
    pub id: String,
    pub name: String,
    pub size: usize,
    pub content: String,
    pub uploaded_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SkillRef {
    pub id: String,
    pub name: String,
    pub size: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemoryTurn {
    pub role: String,
    pub author: String,
    pub content: String,
    pub ts: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LocalChatMemory {
    pub chat_id: String,
    pub turns: Vec<MemoryTurn>,
    pub agent_outputs: Vec<AgentRunOutput>,
    pub skill_ids: Vec<String>,
    pub artifacts: Vec<ArtifactFile>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentRunOutput {
    pub agent_id: String,
    pub agent_name: String,
    pub role: String,
    pub mechanics_ran: Vec<String>,
    pub output: String,
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArtifactFile {
    pub name: String,
    pub lang: String,
    pub size: usize,
    pub source_agent: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrchestrationAgentNode {
    pub id: String,
    pub name: String,
    pub role: String,
    pub task: String,
    pub installed_before: bool,
    pub installed_now: bool,
    /// `pending` | `downloading` | `ready_local` | `running` | `done` | `error`
    pub status: String,
    pub active_phase: String,
    pub mechanics: Vec<AgentMechanic>,
    pub output: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrchestrationLog {
    pub id: u64,
    pub stage: String,
    pub kind: String,
    pub text: String,
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OrchestrationRun {
    pub id: String,
    pub chat_id: String,
    pub goal: String,
    pub merge_strategy: String,
    /// `proposal` | `downloading` | `running` | `merging` | `ready` | `cancelled` | `error`
    pub stage: String,
    pub progress: u8,
    pub needs_download_permission: bool,
    pub missing_agents: Vec<String>,
    pub skills: Vec<SkillRef>,
    pub memory_turns_count: usize,
    pub gateway_url: String,
    pub agents: Vec<OrchestrationAgentNode>,
    pub logs: Vec<OrchestrationLog>,
    pub artifacts: Vec<ArtifactFile>,
    pub merged_summary: String,
    /// How many agents reached a model. Zero means the run produced nothing, and the run should
    /// say so rather than report a merge of empty work as success.
    #[serde(default)]
    pub answered_agents: usize,
    /// How many agents had no model to answer with. Their reports are not merged.
    #[serde(default)]
    pub unanswered_agents: usize,
    pub created_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interaction: Option<serde_json::Value>,
    pub id: u64,
    pub role: String,
    pub author: String,
    pub text: String,
    pub status: String,
    pub ts: i64,
    #[serde(default)]
    pub skills: Vec<SkillRef>,
    #[serde(default)]
    pub run: Option<OrchestrationRun>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeskChat {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
    pub id: String,
    pub session_id: String,
    pub title: String,
    pub messages: Vec<ChatMessage>,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub id: u64,
    pub ts: i64,
    pub user: String,
    pub action: String,
    pub target: String,
    pub summary: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IntegratedAgentRecord {
    pub id: String,
    pub name: String,
    pub role: String,
    pub description: String,
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IntegratedToolRecord {
    pub id: String,
    pub name: String,
    pub category: String,
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScenarioTestRecord {
    pub agent: String,
    pub input: String,
    pub reply: String,
    pub ts: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UsageStats {
    pub chats_sent: u64,
    pub words_received: u64,
    pub integrations_proposed: u64,
    pub integrations_approved: u64,
    pub integrations_cancelled: u64,
    pub pipeline_steps: u64,
    pub gateway_calls: u64,
    pub skills_uploaded: u64,
    pub agents_integrated: Vec<IntegratedAgentRecord>,
    pub tools_integrated: Vec<IntegratedToolRecord>,
    pub scenario_tests: Vec<ScenarioTestRecord>,
    pub session_start: i64,
    pub last_active: i64,
}

impl Default for UsageStats {
    fn default() -> Self {
        let now = chrono::Utc::now().timestamp_millis();
        Self {
            chats_sent: 0,
            words_received: 0,
            integrations_proposed: 0,
            integrations_approved: 0,
            integrations_cancelled: 0,
            pipeline_steps: 0,
            gateway_calls: 0,
            skills_uploaded: 0,
            agents_integrated: Vec::new(),
            tools_integrated: Vec::new(),
            scenario_tests: Vec::new(),
            session_start: now,
            last_active: now,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeskPersistedState {
    pub brain_url: String,
    /// The bridge token, held in memory for this process only. It is never serialised: the
    /// secret belongs in `secret.rs`, and a field that skips serialisation cannot leak into
    /// `state.json` by someone later forgetting to clear it.
    #[serde(skip_serializing, default)]
    pub token: String,
    pub user: String,
    pub activity: Vec<ActivityEntry>,
    pub usage: UsageStats,
    pub chats: Vec<DeskChat>,
    pub next_id: u64,
}

impl Default for DeskPersistedState {
    fn default() -> Self {
        let brain_url = std::env::var("MOSH_BRAIN_URL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "https://mosh-workforce.onrender.com".to_string());
        Self {
            brain_url,
            token: String::new(),
            user: "local".to_string(),
            activity: Vec::new(),
            usage: UsageStats::default(),
            chats: Vec::new(),
            next_id: 1,
        }
    }
}

/// Request sent by a local `/agents/<id>` worker to its ONLY allowed endpoint:
/// `POST /agents` on the local `mosh-desk` server.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalAgentGatewayRequest {
    pub agent_id: String,
    pub chat_id: String,
    #[serde(default)]
    pub run_id: Option<String>,
    #[serde(default)]
    pub phase: String,
    pub task: String,
    #[serde(default)]
    pub skill_ids: Vec<String>,
}

/// Response returned by `mosh-desk` `POST /agents` after injecting saved local
/// memory + uploaded skills and consulting `mosh-brain`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LocalAgentGatewayResponse {
    pub agent_id: String,
    pub agent_name: String,
    pub gateway: String,
    pub mechanics_applied: Vec<String>,
    pub skills_injected: Vec<String>,
    pub memory_turns_used: usize,
    pub reply: String,
    pub artifacts: Vec<ArtifactFile>,
    /// False when no model answered. The reply is then a plain statement of that, not work.
    #[serde(default = "default_true")]
    pub answered: bool,
}

fn default_true() -> bool {
    true
}
