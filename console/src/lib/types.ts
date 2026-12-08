// Response types for the Mosh server API (see crates/mosh-server/src/main.rs).

export type HealthResponse = { status: string }

export type AgentStatus = {
  name: string
  channel: string
  enabled: boolean
  phone_number_id?: string | null
  graph_version?: string | null
  webhook_url?: string | null
  webhook_path?: string
  conversations?: number
  brain_powered?: boolean
  model?: string
  queries?: number
  endpoint?: string
}

export type StatusResponse = {
  name: string
  model: string
  groq_url: string
  keys: number
  db: boolean
  agents: {
    support: AgentStatus & { conversations: number }
    research: AgentStatus & { queries: number }
    tools: { count: number; endpoint: string }
    workforce: { count: number; agents: string[]; endpoint: string }
  }
}

export type WorkforceAgent = {
  id: string
  name: string
  role: string
  description: string
  brain_powered?: boolean
}

export type AgentsListResponse = {
  count: number
  /** [support, research, { workforce: [...] }] */
  agents: Array<Partial<WorkforceAgent> & { workforce?: WorkforceAgent[] }>
}

export type SupportTestResponse = {
  wa_id: string
  reply: string
  sent?: boolean | null
}

export type ResearchResponse = {
  topic: string
  focus: string
  depth: string
  report: string
}

export type AgentRunResponse = {
  agent: string
  reply: string
}

export type ToolParam = {
  name: string
  kind: string
  required: boolean
  description: string
}

export type Tool = {
  id: string
  name: string
  description: string
  category: string
  params: ToolParam[]
}

export type ToolsListResponse = {
  count: number
  tools: Tool[]
}

export type ToolRunResponse = {
  tool: string
  result: unknown
}

export type FileListResponse = {
  files: string[]
}

export type FileContentResponse = {
  name: string
  content: string
  size: number
}

// ---- Chat sessions -------------------------------------------------------

export type SessionMessage = {
  role: 'user' | 'assistant' | string
  content: string
}

export type SessionSummary = {
  id: string
  title: string
  message_count: number
}

export type SessionsListResponse = {
  count: number
  sessions: SessionSummary[]
}

export type SessionMessagesResponse = {
  session_id: string
  messages: SessionMessage[]
}

export type CreateSessionResponse = {
  session_id: string
}
