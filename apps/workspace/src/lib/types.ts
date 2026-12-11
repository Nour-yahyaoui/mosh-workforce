// The shapes `mosh-desk` sends, written once.
//
// Hand-written rather than generated: the desk's JSON is stable and small, and a generator would
// drag a schema step into a Rust project to save forty lines. Every field that can be absent is
// optional here, because the desk is versioned separately from this app and an older desk must
// degrade rather than crash the surface.

export type Mode = 'build' | 'plan';

export interface SkillRef {
  id: string;
  name: string;
  size: number;
}

export interface SkillFile extends SkillRef {
  content: string;
  uploaded_at: number;
}

export interface ArtifactFile {
  name: string;
  lang: string;
  size: number;
  source_agent: string;
}

export interface AgentMechanic {
  phase: string;
  label: string;
}

export interface AgentNode {
  id: string;
  name: string;
  role: string;
  task: string;
  installed_before: boolean;
  installed_now: boolean;
  status: string;
  active_phase: string;
  mechanics: AgentMechanic[];
  output: string;
}

export interface RunLog {
  id: number;
  stage: string;
  kind: string;
  text: string;
  ts: number;
}

export interface OrchestrationRun {
  id: string;
  chat_id: string;
  goal: string;
  merge_strategy: string;
  stage: string;
  progress: number;
  needs_download_permission: boolean;
  missing_agents: string[];
  skills: SkillRef[];
  memory_turns_count: number;
  gateway_url: string;
  agents: AgentNode[];
  logs: RunLog[];
  artifacts: ArtifactFile[];
  merged_summary: string;
  answered_agents: number;
  unanswered_agents: number;
  created_at: number;
}

export interface ChatMessage {
  id: number;
  role: string;
  author: string;
  text: string;
  status: string;
  ts: number;
  skills: SkillRef[];
  run: OrchestrationRun | null;
}

export interface DeskChat {
  id: string;
  session_id: string;
  title: string;
  messages: ChatMessage[];
  updated_at: number;
  workspace_id?: string;
}

export interface ActivityEntry {
  id: number;
  ts: number;
  user: string;
  action: string;
  target: string;
  summary: string;
}

export interface UsageStats {
  chats_sent: number;
  words_received: number;
  integrations_proposed: number;
  integrations_approved: number;
  integrations_cancelled: number;
  pipeline_steps: number;
  gateway_calls: number;
  skills_uploaded: number;
  agents_integrated: { id: string; name: string; role: string; description: string; ts: number }[];
  tools_integrated: { id: string; name: string; category: string; ts: number }[];
  scenario_tests: { agent: string; input: string; reply: string; ts: number }[];
  session_start: number;
  last_active: number;
}

export interface DeskState {
  brain_url: string;
  user: string;
  activity: ActivityEntry[];
  usage: UsageStats;
  chats: DeskChat[];
  token_set?: boolean;
}

export interface LocalAgent {
  manifest: {
    id: string;
    brain_id: string;
    name: string;
    role: string;
    version: string;
    description: string;
    gateway: string;
    mechanics: AgentMechanic[];
    system_mechanics: string;
  };
  installed: boolean;
  local_path: string;
  github_source: string;
}

export interface DeskSnapshot {
  state: DeskState;
  local_agents: LocalAgent[];
  skills: SkillFile[];
}

export interface FileEntry {
  name: string;
  key: string;
  lang: string;
  size: number;
}

export interface WorkspaceTree {
  chats: {
    name: string;
    updated_at: number;
    projects: { name: string; updated_at: number; files: FileEntry[] }[];
    loose_files: FileEntry[];
  }[];
  file_count: number;
}

export interface BuildInfo {
  version?: string;
  version_name?: string;
  commit?: string;
  design?: string;
  description?: string;
}

/** The parsed result of one `send`, before a stream is opened. */
export interface SendResult {
  mode: 'chat' | 'orchestrate';
  assistant_msg_id?: number;
  run?: OrchestrationRun;
  chat?: DeskChat;
  error?: string;
}
