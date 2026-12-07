// ---------------------------------------------------------------------------
// Central API client. Every call to the Mosh server goes through here.
//
// - Base URL comes from the store's serverUrl (configured in the UI).
// - If an auth token is set, it is attached as a bearer header. Auth is not
//   wired yet, so the token stays empty; the hook is already in place so
//   enabling auth later is a one-line change (populate store.token from the
//   login response).
// - Mutating calls record an activity entry so the Activity tab always shows
//   who did what when.
// - Streaming chat uses the SSE endpoint and parses events incrementally.
// ---------------------------------------------------------------------------

import { getStore, recordActivity } from './store'
import type {
  AgentsListResponse,
  FileContentResponse,
  FileListResponse,
  HealthResponse,
  StatusResponse,
  SupportTestResponse,
  ResearchResponse,
  AgentRunResponse,
  ToolRunResponse,
  ToolsListResponse,
  CreateSessionResponse,
  SessionsListResponse,
  SessionMessagesResponse,
} from './types'

function base(): string {
  let u = (getStore().serverUrl || '').trim()
  if (!u) u = 'https://mosh-workforce.onrender.com'
  return u.replace(/\/+$/, '')
}

function authHeaders(extra: Record<string, string> = {}): Record<string, string> {
  const h = { ...extra }
  const token = getStore().token
  if (token) h['Authorization'] = token
  return h
}

function errFrom(resp: Response, data: unknown): string {
  if (data && typeof data === 'object' && 'error' in data) {
    const e = (data as { error?: unknown }).error
    if (typeof e === 'string' && e) return e
  }
  if (typeof data === 'string' && data) return data
  return `HTTP ${resp.status}`
}

type RequestOptions = {
  activity?: { action: string; target?: string; summary?: string }
}

// Generic JSON request.
async function request<T>(
  method: string,
  path: string,
  body?: unknown,
  { activity }: RequestOptions = {},
): Promise<T> {
  const url = base() + path
  let resp: Response
  try {
    resp = await fetch(url, {
      method,
      headers: authHeaders(body != null ? { 'Content-Type': 'application/json' } : {}),
      body: body != null ? JSON.stringify(body) : undefined,
    })
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    throw new Error(`Cannot reach server at ${url} (${msg})`)
  }

  const ct = resp.headers.get('content-type') || ''
  const data: unknown = ct.includes('application/json') ? await resp.json() : await resp.text()

  if (!resp.ok) throw new Error(errFrom(resp, data))

  if (activity) recordActivity(activity)
  return data as T
}

// ---- Endpoints -----------------------------------------------------------

export const api = {
  health: () => request<HealthResponse>('GET', '/api/health'),

  status: () => request<StatusResponse>('GET', '/api/status'),

  agentsStatus: () => request<Record<string, unknown>>('GET', '/api/agents/status'),

  listAgents: () => request<AgentsListResponse>('GET', '/api/agents'),

  // Support agent: { message, to? } -> { wa_id, reply, sent }
  testSupport: (message: string, to?: string) =>
    request<SupportTestResponse>(
      'POST',
      '/api/agents/support/test',
      { message, to },
      { activity: { action: 'support.test', target: 'support', summary: message } },
    ),

  // Research: { topic, focus?, depth? } -> { topic, focus, depth, report }
  runResearch: (topic: string, focus?: string, depth?: string) =>
    request<ResearchResponse>(
      'POST',
      '/api/agents/research',
      { topic, focus, depth },
      { activity: { action: 'research.run', target: 'research', summary: topic } },
    ),

  // Workforce agent: { id } + { input, context? } -> { agent, reply }
  runAgent: (id: string, input: string, context?: string) =>
    request<AgentRunResponse>(
      'POST',
      `/api/agents/${encodeURIComponent(id)}`,
      { input, context },
      { activity: { action: 'agent.run', target: id, summary: input } },
    ),

  // Tool: { id } + args object -> { tool, result }
  runTool: (id: string, args: Record<string, unknown>) =>
    request<ToolRunResponse>(
      'POST',
      `/api/tools/${encodeURIComponent(id)}`,
      args,
      { activity: { action: 'tool.run', target: id, summary: JSON.stringify(args) } },
    ),

  listTools: () => request<ToolsListResponse>('GET', '/api/tools'),

  listFiles: () => request<FileListResponse>('GET', '/api/files'),

  // ---- Chat sessions (separate, persisted chats) -----------------------
  createSession: () =>
    request<CreateSessionResponse>('POST', '/api/sessions', {}, {
      activity: { action: 'chat.new', target: 'session', summary: 'New chat' },
    }),

  listSessions: () => request<SessionsListResponse>('GET', '/api/sessions'),

  getSessionMessages: (id: string) =>
    request<SessionMessagesResponse>('GET', `/api/sessions/${encodeURIComponent(id)}/messages`),

  deleteSession: (id: string) =>
    request<{ deleted: string }>('DELETE', `/api/sessions/${encodeURIComponent(id)}`, undefined, {
      activity: { action: 'chat.delete', target: 'session', summary: id },
    }),

  // Text files come back as JSON { name, content, size }; binary as a blob.
  async getFile(name: string): Promise<FileContentResponse | { blob: Blob; name: string }> {
    const url = base() + '/api/file?name=' + encodeURIComponent(name)
    let resp: Response
    try {
      resp = await fetch(url, { headers: authHeaders() })
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      throw new Error(`Cannot reach server at ${url} (${msg})`)
    }
    if (!resp.ok) {
      let data: unknown = null
      try {
        data = await resp.json()
      } catch {
        /* ignore */
      }
      throw new Error(errFrom(resp, data))
    }
    recordActivity({ action: 'file.open', target: name, summary: name })
    const ct = resp.headers.get('content-type') || ''
    if (ct.includes('application/json')) {
      return (await resp.json()) as FileContentResponse
    }
    return { blob: await resp.blob(), name }
  },
}

// Streaming chat via SSE. Calls onWord(word) per token, onDone(full) at the
// end, onError(msg) on failure. Records an activity entry when the stream ends.
// Returns a cancel function so the caller can abort an in-flight reply.
export function streamChat(
  message: string,
  {
    sessionId,
    onWord,
    onDone,
    onError,
  }: {
    sessionId?: string
    onWord?: (word: string) => void
    onDone?: (full: string, sessionId?: string) => void
    onError?: (msg: string) => void
  },
): () => void {
  const url = base() + '/api/chat'
  const controller = new AbortController()
  let started = false
  let settled = false
  let full = ''
  let resolvedSessionId = sessionId

  const settleError = (msg: string) => {
    if (settled) return
    settled = true
    recordActivity({ action: 'chat.send', target: 'chat', summary: message })
    onError?.(msg)
  }

  fetch(url, {
    method: 'POST',
    headers: authHeaders({ 'Content-Type': 'application/json' }),
    body: JSON.stringify({ message, session_id: sessionId }),
    signal: controller.signal,
  })
    .then(async (resp) => {
      if (!resp.ok || !resp.body) {
        let detail = ''
        try {
          const data = await resp.json()
          if (data && typeof data === 'object' && typeof data.error === 'string') detail = data.error
        } catch {
          /* not JSON */
        }
        throw new Error(detail || 'HTTP ' + resp.status)
      }
      const reader = resp.body.getReader()
      const dec = new TextDecoder()
      let buf = ''
      while (true) {
        const { done, value } = await reader.read()
        if (done) break
        buf += dec.decode(value, { stream: true })
        let idx: number
        while ((idx = buf.indexOf('\n\n')) >= 0) {
          const raw = buf.slice(0, idx)
          buf = buf.slice(idx + 2)
          const line = raw.split('\n').find((l) => l.startsWith('data: '))
          if (!line) continue
          let data: { type?: string; word?: string; error?: string; session_id?: string }
          try {
            data = JSON.parse(line.slice(6))
          } catch {
            continue
          }
          if (data.type === 'word') {
            if (!started) {
              started = true
              onWord?.('')
            }
            full += data.word || ''
            onWord?.(data.word || '')
          } else if (data.type === 'done') {
            if (!settled) {
              if (data.session_id) resolvedSessionId = data.session_id
              settled = true
              recordActivity({ action: 'chat.send', target: 'chat', summary: message })
              onDone?.(full, resolvedSessionId)
            }
          } else if (data.type === 'error') {
            settleError(data.error || 'stream error')
          }
        }
      }
      // Stream ended without an explicit done event.
      if (started && !settled) {
        settled = true
        recordActivity({ action: 'chat.send', target: 'chat', summary: message })
        onDone?.(full, resolvedSessionId)
      }
    })
    .catch((e: unknown) => {
      if (controller.signal.aborted) {
        // User cancelled; do not record or report an error.
        return
      }
      settleError(e instanceof Error ? e.message : String(e))
    })

  return () => controller.abort()
}
