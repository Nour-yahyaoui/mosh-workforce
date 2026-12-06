import { store, recordActivity } from './store'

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
// ---------------------------------------------------------------------------

function base() {
  let u = (store.serverUrl || '').trim()
  if (!u) u = 'http://localhost:8080'
  return u.replace(/\/+$/, '')
}

function authHeaders(extra) {
  const h = { ...(extra || {}) }
  if (store.token) h['Authorization'] = store.token
  return h
}

function errFrom(resp, data) {
  if (data && typeof data === 'object' && data.error) return data.error
  if (typeof data === 'string' && data) return data
  return `HTTP ${resp.status}`
}

// Generic JSON request.
async function request(method, path, body, { activity } = {}) {
  const url = base() + path
  let resp
  try {
    resp = await fetch(url, {
      method,
      headers: authHeaders(body != null ? { 'Content-Type': 'application/json' } : {}),
      body: body != null ? JSON.stringify(body) : undefined,
    })
  } catch (e) {
    const msg = `Cannot reach server at ${url} (${e.message})`
    throw new Error(msg)
  }

  let data = null
  const ct = resp.headers.get('content-type') || ''
  if (ct.includes('application/json')) data = await resp.json()
  else data = await resp.text()

  if (!resp.ok) throw new Error(errFrom(resp, data))

  if (activity) recordActivity(activity)
  return data
}

// ---- Endpoints -----------------------------------------------------------

export const api = {
  health: () => request('GET', '/api/health'),

  status: () => request('GET', '/api/status'),

  agentsStatus: () => request('GET', '/api/agents/status'),

  listAgents: () => request('GET', '/api/agents'),

  // Support agent: { message, to? } -> { wa_id, reply, sent }
  testSupport: (message, to) =>
    request(
      'POST',
      '/api/agents/support/test',
      { message, to },
      { activity: { action: 'support.test', target: 'support', summary: message } },
    ),

  // Research: { topic, focus?, depth? } -> { topic, focus, depth, report }
  runResearch: (topic, focus, depth) =>
    request(
      'POST',
      '/api/agents/research',
      { topic, focus, depth },
      { activity: { action: 'research.run', target: 'research', summary: topic } },
    ),

  // Workforce agent: { id } + { input, context? } -> { agent, reply }
  runAgent: (id, input, context) =>
    request(
      'POST',
      `/api/agents/${encodeURIComponent(id)}`,
      { input, context },
      { activity: { action: 'agent.run', target: id, summary: input } },
    ),

  // Tool: { id } + args object -> { tool, result }
  runTool: (id, args) =>
    request(
      'POST',
      `/api/tools/${encodeURIComponent(id)}`,
      args,
      { activity: { action: 'tool.run', target: id, summary: JSON.stringify(args) } },
    ),

  listTools: () => request('GET', '/api/tools'),

  listFiles: () => request('GET', '/api/files'),

  // Text files come back as JSON { name, content, size }; binary as a blob.
  async getFile(name) {
    const url = base() + '/api/file?name=' + encodeURIComponent(name)
    const resp = await fetch(url, { headers: authHeaders() })
    if (!resp.ok) {
      let data = null
      try {
        data = await resp.json()
      } catch {
        /* ignore */
      }
      throw new Error(errFrom(resp, data))
    }
    recordActivity({ action: 'file.open', target: name, summary: name })
    const ct = resp.headers.get('content-type') || ''
    if (ct.includes('application/json')) return await resp.json()
    return { blob: await resp.blob(), name }
  },
}

// Streaming chat via SSE. Calls onWord(word) per token, onDone() at the end,
// onError(msg) on failure. Records an activity entry when the stream finishes.
export function streamChat(message, { onWord, onDone, onError }) {
  const url = base() + '/api/chat'
  let started = false
  let full = ''
  fetch(url, {
    method: 'POST',
    headers: authHeaders({ 'Content-Type': 'application/json' }),
    body: JSON.stringify({ message }),
  })
    .then(async (resp) => {
      if (!resp.ok || !resp.body) throw new Error('HTTP ' + resp.status)
      const reader = resp.body.getReader()
      const dec = new TextDecoder()
      let buf = ''
      while (true) {
        const { done, value } = await reader.read()
        if (done) break
        buf += dec.decode(value, { stream: true })
        let idx
        while ((idx = buf.indexOf('\n\n')) >= 0) {
          const raw = buf.slice(0, idx)
          buf = buf.slice(idx + 2)
          const line = raw.split('\n').find((l) => l.startsWith('data: '))
          if (!line) continue
          let data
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
            full += data.word
            onWord?.(data.word)
          } else if (data.type === 'done') {
            recordActivity({ action: 'chat.send', target: 'chat', summary: message })
            onDone?.(full)
          } else if (data.type === 'error') {
            recordActivity({ action: 'chat.send', target: 'chat', summary: message })
            onError?.(data.error)
          }
        }
      }
      // Stream ended without an explicit done event.
      if (started) {
        recordActivity({ action: 'chat.send', target: 'chat', summary: message })
        onDone?.(full)
      }
    })
    .catch((e) => {
      if (!started) {
        recordActivity({ action: 'chat.send', target: 'chat', summary: message })
        onError?.(e.message)
      }
    })
}
