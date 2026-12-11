// Every request this app makes, in one place.
//
// All of them go to `/desk/...` on this origin (see `app/desk/[...path]/route.ts`), so nothing here
// knows the desk's address and no request carries a token.

import type {
  BuildInfo,
  DeskSnapshot,
  DeskChat,
  SendResult,
  WorkspaceTree,
  Mode,
} from './types'

const base = '/desk/api/desk'

/**
 * The desk refused because nobody is signed in.
 *
 * The desk answers a signed-out caller with `401 {"error":"Continue with GitHub",
 * "login_url":"/auth/login"}` — a fact about the account, not about the network. Reporting it as
 * "cannot reach the desk" (which is what the first version did) sends a person to check a process
 * that is running perfectly well. The distinction is carried as its own error type so callers can
 * offer the one action that helps.
 */
export class SignedOut extends Error {
  constructor(message = 'Continue with GitHub') {
    super(message)
    this.name = 'SignedOut'
  }
}

async function json<T>(res: Response): Promise<T> {
  const text = await res.text()
  let body: unknown = null
  try {
    body = text ? JSON.parse(text) : null
  } catch {
    throw new Error(`The desk sent something that is not JSON (HTTP ${res.status}).`)
  }
  if (!res.ok) {
    const message =
      body && typeof body === 'object' && 'error' in body && typeof body.error === 'string'
        ? body.error
        : `Request failed (HTTP ${res.status}).`
    if (res.status === 401) throw new SignedOut(message)
    throw new Error(message)
  }
  return body as T
}

const get = (path: string) => fetch(`${base}${path}`, { cache: 'no-store' })

export const api = {
  snapshot: (): Promise<DeskSnapshot> => get('/state').then(json<DeskSnapshot>),

  build: (): Promise<BuildInfo> => get('/build').then(json<BuildInfo>),

  brainHealth: (): Promise<{ ok: boolean; error?: string }> =>
    get('/brain-health').then(json<{ ok: boolean; error?: string }>),

  createChat: (): Promise<DeskChat> =>
    fetch(`${base}/chats`, { method: 'POST' }).then(json<DeskChat>),

  deleteChat: (id: string): Promise<unknown> =>
    fetch(`${base}/chats/${encodeURIComponent(id)}`, { method: 'DELETE' }).then(json<unknown>),

  /**
   * Hand a message to the desk and learn what kind of turn it became.
   *
   * The desk decides: a build request whose plan names agents returns `orchestrate` (with a run to
   * show), everything else returns `chat` with the id of the assistant message to stream into. The
   * UI must not guess this — guessing is how a build request sat waiting for a stream that was
   * never going to open.
   */
  send: (
    chatId: string,
    message: string,
    skillIds: string[],
    mode: Mode,
  ): Promise<SendResult> =>
    fetch(`${base}/chats/${encodeURIComponent(chatId)}/send`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ message, skill_ids: skillIds, mode }),
    }).then(json<SendResult>),

  executeRun: (runId: string): Promise<{ run?: unknown; error?: string }> =>
    fetch(`${base}/runs/${encodeURIComponent(runId)}/execute`, { method: 'POST' }).then(
      json<{ run?: unknown; error?: string }>,
    ),

  cancelRun: (runId: string): Promise<{ run?: unknown; error?: string }> =>
    fetch(`${base}/runs/${encodeURIComponent(runId)}/cancel`, { method: 'POST' }).then(
      json<{ run?: unknown; error?: string }>,
    ),

  tree: (): Promise<WorkspaceTree> => get('/workspace').then(json<WorkspaceTree>),

  /**
   * Read one produced file.
   *
   * `preview_url` is built by the desk and is desk-relative (`/api/desk/preview/...`); this app
   * serves the same document at `/preview/...`, so the URL is rebased rather than trusted as-is.
   * Rebuilding it here instead would be a second implementation of a rule the desk already owns.
   */
  file: (key: string): Promise<{ name: string; content: string; preview_url: string | null }> =>
    get(`/local-file?key=${encodeURIComponent(key)}`).then(
      json<{ name: string; content: string; preview_url: string | null }>,
    ),

  uploadSkill: (name: string, content: string): Promise<unknown> =>
    fetch(`${base}/skills`, {
      method: 'POST',
      headers: { 'content-type': 'application/json' },
      body: JSON.stringify({ name, content }),
    }).then(json<unknown>),

  deleteSkill: (id: string): Promise<unknown> =>
    fetch(`${base}/skills/${encodeURIComponent(id)}`, { method: 'DELETE' }).then(json<unknown>),

  installAgent: (id: string): Promise<unknown> =>
    fetch(`${base}/local-agents/${encodeURIComponent(id)}/install`, { method: 'POST' }).then(
      json<unknown>,
    ),

  uninstallAgent: (id: string): Promise<unknown> =>
    fetch(`${base}/local-agents/${encodeURIComponent(id)}`, { method: 'DELETE' }).then(json<unknown>),

  clearActivity: (): Promise<unknown> =>
    fetch(`${base}/activity/clear`, { method: 'POST' }).then(json<unknown>),

  resetUsage: (): Promise<unknown> =>
    fetch(`${base}/usage/reset`, { method: 'POST' }).then(json<unknown>),

  /**
   * Sign out of the desk.
   *
   * The desk refuses a write with no `Origin` (see `apps/desk/src/auth.rs`), and it compares that
   * origin against its own address — which this app is not. The browser therefore cannot call
   * `/auth/logout` on the desk, and this proxy will not forward it either. The `GET /signin/leave`
   * route makes that one call from the server, where there is no `Origin` to disagree with.
   */
  signOut: (): Promise<unknown> => fetch('/signin/leave', { method: 'POST' }).then(json<unknown>),

  /** The desk's `preview_url` is `/api/desk/preview/...`; this app serves it at `/preview/...`. */
  previewSrc(previewUrl: string): string {
    return previewUrl.replace(/^\/api\/desk\/preview\//, '/preview/')
  },
}

export interface StreamHandlers {
  onWord: (word: string) => void
  onDone: () => void
  onError: (message: string) => void
}

/**
 * Stream one answer.
 *
 * The desk emits `data: {"type":"word","word":"…"}` per token and one terminal
 * `{"type":"done"|"error"}`. It also sends `: keep-alive` comments, which must be skipped rather
 * than treated as events — parsing one as JSON is what made the old surface show a JSON error in
 * the middle of an answer.
 *
 * Returns an abort function. Aborting is the only way to stop paying for an answer nobody reads.
 */
export function streamAnswer(
  chatId: string,
  assistantMsgId: number,
  message: string,
  skillIds: string[],
  mode: Mode,
  handlers: StreamHandlers,
): () => void {
  const controller = new AbortController()
  void (async () => {
    try {
      const res = await fetch(
        `${base}/chats/${encodeURIComponent(chatId)}/stream`,
        {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({
            assistant_msg_id: assistantMsgId,
            message,
            skill_ids: skillIds,
            // The tier follows the mode, and the desk forwards it to the brain: build work is the
            // heavy tier, a plan is a conversation. Deciding this from the message text would send
            // "explain this code" to the expensive model.
            role: mode === 'build' ? 'coding' : 'thinking',
            mode,
          }),
          signal: controller.signal,
        },
      )
      if (!res.ok || !res.body) {
        handlers.onError(
          res.status === 403
            ? 'The desk refused this request. Reload the workspace and try again.'
            : `The desk answered HTTP ${res.status}.`,
        )
        return
      }
      const reader = res.body.getReader()
      const decoder = new TextDecoder()
      let buffer = ''
      let finished = false
      while (!finished) {
        const { value, done } = await reader.read()
        if (done) break
        // Frame boundaries are `\n\n` today, but a proxy or a future desk may emit CRLF. Normalising
        // here costs one replace per chunk and means the parser has one shape to handle.
        buffer += decoder.decode(value, { stream: true }).replace(/\r\n/g, '\n')
        let index: number
        while ((index = buffer.indexOf('\n\n')) !== -1) {
          const frame = buffer.slice(0, index)
          buffer = buffer.slice(index + 2)
          for (const line of frame.split('\n')) {
            // `: keep-alive` and any other comment: not an event.
            if (!line.startsWith('data:')) continue
            const payload = line.slice(5).trim()
            if (!payload) continue
            let event: { type?: string; word?: string; error?: string }
            try {
              event = JSON.parse(payload)
            } catch {
              continue
            }
            if (event.type === 'word' && typeof event.word === 'string') {
              handlers.onWord(event.word)
            } else if (event.type === 'done') {
              finished = true
              handlers.onDone()
            } else if (event.type === 'error') {
              finished = true
              handlers.onError(event.error ?? 'The answer stopped early.')
            }
          }
        }
      }
      if (!finished) handlers.onDone()
    } catch (error) {
      if (error instanceof Error && error.name === 'AbortError') {
        handlers.onDone()
        return
      }
      handlers.onError(error instanceof Error ? error.message : 'The answer could not be read.')
    }
  })()
  return () => controller.abort()
}
