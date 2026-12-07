'use client'

// ---------------------------------------------------------------------------
// Persisted client store. Everything the console remembers lives here and is
// written to localStorage, so the server URL, the auth token (added later) and
// the full activity log survive a refresh.
//
// This is the React counterpart of the old Vue `reactive` store: a single
// observable object (`store`) plus a `useStore()` hook backed by
// `useSyncExternalStore`. Components mutate through the exported helpers, and
// every mutation re-renders the subscribers.
//
// The activity log is the foundation for "who did what when". Today every
// action is recorded with the local user (or whatever name is set here). When
// real auth lands, the `user` field is populated from the authenticated
// session and the existing log/view keep working unchanged.
// ---------------------------------------------------------------------------

import { useSyncExternalStore } from 'react'

const KEY = 'mosh-console-store-v1'

export type ServerStatus = {
  ok: boolean
  health?: { status: string }
  error?: string
  at: number
}

export type ActivityEntry = {
  id: number
  ts: number
  user: string
  action: string
  target: string
  summary: string
}

/** A locally-integrated agent (demo roster — survives refresh). */
export type IntegratedAgent = {
  id: string
  name: string
  role: string
  description: string
  ts: number
}

/** A locally-integrated tool (demo roster — survives refresh). */
export type IntegratedTool = {
  id: string
  name: string
  category: string
  ts: number
}

/** A recorded scenario test of an integrated agent. */
export type ScenarioTest = {
  agent: string
  input: string
  reply: string
  ts: number
}

/**
 * Local usage counters and demo rosters. Persisted so the "my usage" view
 * survives a refresh. No auth: everything is attributed to the local user.
 * The counters are the source for the Usage tab.
 */
export type Usage = {
  /** Free-chat messages sent to the server. */
  chatsSent: number
  /** Words streamed back from the server in free chat. */
  wordsReceived: number
  /** Integration proposals Mosh made (ask-first). */
  integrationsProposed: number
  /** Proposals the user approved. */
  integrationsApproved: number
  /** Proposals the user declined. */
  integrationsCancelled: number
  /** Pipeline steps executed across all integrations. */
  pipelineSteps: number
  /** Scenario tests run against integrated agents. */
  scenarioTests: ScenarioTest[]
  /** Agents integrated (demo roster). */
  agentsIntegrated: IntegratedAgent[]
  /** Tools integrated (demo roster). */
  toolsIntegrated: IntegratedTool[]
  /** Timestamp of the first recorded action this session (for uptime). */
  sessionStart: number
  /** Timestamp of the last recorded action. */
  lastActive: number
}

export const emptyUsage = (): Usage => ({
  chatsSent: 0,
  wordsReceived: 0,
  integrationsProposed: 0,
  integrationsApproved: 0,
  integrationsCancelled: 0,
  pipelineSteps: 0,
  scenarioTests: [],
  agentsIntegrated: [],
  toolsIntegrated: [],
  sessionStart: Date.now(),
  lastActive: Date.now(),
})

// ---- Chat sessions -------------------------------------------------------
// Separate, persisted chats. Each chat is bound to a server session id so
// Mosh keeps isolated context (a new chat starts clean and never sees another
// chat's turns). Chats are persisted to localStorage and synced from the
// server on load.

export type ChatMessage = {
  id: number
  role: 'user' | 'assistant'
  text: string
  status?: 'streaming' | 'done' | 'error'
  /** Optional guided-integration build state (ask-first agent/tool flow). */
  build?: unknown
}

export type Chat = {
  /** Local id (UI key). */
  id: string
  /** Server session id — the isolated context Mosh uses for this chat. */
  sessionId: string
  title: string
  messages: ChatMessage[]
  updatedAt: number
}

export type ChatList = Chat[]

export type StoreState = {
  /** The Mosh server base URL. Defaults to the public Render instance. */
  serverUrl: string
  /** Auth token — empty until auth is wired in. api.ts attaches it as a bearer header automatically when present. */
  token: string
  /** Who is acting. Defaults to "local"; set to a name, or later pulled from the authenticated session. */
  user: string
  /** Activity log, newest first. */
  activity: ActivityEntry[]
  /** Connection status snapshot from /api/health */
  serverStatus: ServerStatus | null
  lastCheck: number
  /** Local usage counters + demo rosters for the Usage tab. */
  usage: Usage
  /** Persisted, separate chat sessions (each bound to a server session id). */
  chats: ChatList
}

let state: StoreState = {
  serverUrl: 'https://mosh-workforce.onrender.com',
  token: '',
  user: 'local',
  activity: [],
  serverStatus: null,
  lastCheck: 0,
  usage: emptyUsage(),
  chats: [],
}

// Hooks are exported from this module too, so disable the fast-refresh lint
// concern by keeping the store and the hook together intentionally.
let _aid = 0
const listeners = new Set<() => void>()

function emit() {
  for (const l of listeners) l()
}

function setState(patch: Partial<StoreState>) {
  state = { ...state, ...patch }
  emit()
}

/** Mutable view of the store for non-React consumers (api.ts). */
export function getStore(): StoreState {
  return state
}

/** Subscribe to store changes. Returns an unsubscribe function. */
export function subscribe(listener: () => void): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

function persist() {
  try {
    localStorage.setItem(
      KEY,
      JSON.stringify({
        serverUrl: state.serverUrl,
        token: state.token,
        user: state.user,
        activity: state.activity,
        usage: state.usage,
        chats: state.chats,
      }),
    )
  } catch {
    /* storage may be unavailable; ignore */
  }
}

/** Load the persisted fields from localStorage. Safe to call more than once. */
export function loadStore() {
  let patch: Partial<StoreState> = {}
  try {
    const raw = localStorage.getItem(KEY)
    if (raw) {
      const data = JSON.parse(raw) as Partial<StoreState> & { activity?: ActivityEntry[] }
      // Migration: the old default was http://localhost:8080. If a stored value
      // is exactly that stale default, drop it so the console falls back to the
      // public Render instance instead of trying a non-existent local server.
      const stale = typeof data.serverUrl === 'string'
        ? /^http:\/\/(localhost|127\.0\.0\.1):8080\/?$/i.test(data.serverUrl.trim())
        : false
      if (typeof data.serverUrl === 'string' && data.serverUrl.trim() && !stale) {
        patch.serverUrl = data.serverUrl
      }
      if (typeof data.token === 'string') patch.token = data.token
      if (typeof data.user === 'string' && data.user) patch.user = data.user
      if (Array.isArray(data.activity)) {
        patch.activity = data.activity
        // Keep activity ids unique across reloads.
        const maxId = data.activity.reduce((m, a) => Math.max(m, Number(a.id) || 0), 0)
        _aid = Math.max(_aid, maxId)
      }
      if (data.usage && typeof data.usage === 'object') {
        // Restore the persisted usage, keeping any rosters capped and sane.
        const u = { ...emptyUsage(), ...(data.usage as Partial<Usage>) }
        u.agentsIntegrated = Array.isArray(u.agentsIntegrated) ? u.agentsIntegrated.slice(0, 50) : []
        u.toolsIntegrated = Array.isArray(u.toolsIntegrated) ? u.toolsIntegrated.slice(0, 50) : []
        u.scenarioTests = Array.isArray(u.scenarioTests) ? u.scenarioTests.slice(0, 50) : []
        patch.usage = u
      }
      if (Array.isArray(data.chats)) {
        // Restore persisted chats. Keep messages sane; drop anything without a
        // server session id (those never had isolated context).
        const chats: ChatList = data.chats
          .filter(
            (c) =>
              c &&
              typeof c.id === 'string' &&
              typeof c.sessionId === 'string' &&
              c.sessionId,
          )
          .map((c) => ({
            id: c.id,
            sessionId: c.sessionId,
            title: typeof c.title === 'string' && c.title ? c.title : 'New chat',
            updatedAt: Number(c.updatedAt) || 0,
            messages: Array.isArray(c.messages)
              ? c.messages
                  .filter(
                    (m) =>
                      m &&
                      (m.role === 'user' || m.role === 'assistant') &&
                      typeof m.text === 'string',
                  )
                  .map((m, i) => ({
                    id: Number(m.id) > 0 ? Number(m.id) : i + 1,
                    role: m.role,
                    text: m.text,
                    status: 'done' as const,
                    build: m.build,
                  }))
              : [],
          }))
          .sort((a, b) => b.updatedAt - a.updatedAt)
        patch.chats = chats
      }
    }
  } catch {
    /* corrupt storage; ignore */
  }
  if (state.activity.length && patch.activity) {
    // Already loaded once; don't clobber freshly recorded entries.
    delete patch.activity
  }
  setState(patch)
}

/** Persist the configuration fields (server URL, token, user). */
export function saveConfig() {
  persist()
}

/** Persist every persistent field (used after activity updates). */
export function persistAll() {
  persist()
}

/** Update one or more configuration fields and persist them. */
export function updateConfig(patch: Partial<Pick<StoreState, 'serverUrl' | 'token' | 'user'>>) {
  setState(patch)
  persist()
}

/** Replace the connection status snapshot. */
export function setServerStatus(status: ServerStatus | null) {
  setState({ serverStatus: status, lastCheck: Date.now() })
}

/**
 * Record one action in the activity log. Called by api.ts for every mutating
 * request so the Activity tab always reflects what happened.
 */
export function recordActivity({
  action,
  target = '',
  summary = '',
  user,
}: {
  action: string
  target?: string
  summary?: string
  user?: string
}) {
  const entry: ActivityEntry = {
    id: ++_aid,
    ts: Date.now(),
    user: user || state.user || 'local',
    action,
    target,
    summary: summary || '',
  }
  // Cap the log so localStorage stays small.
  const activity = [entry, ...state.activity].slice(0, 1000)
  state = { ...state, activity }
  emit()
  persist()
}

export function clearActivity() {
  state = { ...state, activity: [] }
  emit()
  persist()
}

/**
 * Merge a patch into the usage counters/rosters and persist. Used by the
 * guided integration flow and free chat to keep the Usage tab accurate.
 * Every call bumps `lastActive` so the session feels alive.
 */
export function recordUsage(patch: Partial<Usage>) {
  const usage: Usage = { ...state.usage, ...patch, lastActive: Date.now() }
  if (!usage.sessionStart) usage.sessionStart = Date.now()
  state = { ...state, usage }
  emit()
  persist()
}

/** Reset all usage counters and demo rosters (used by the Usage tab). */
export function resetUsage() {
  state = { ...state, usage: emptyUsage() }
  emit()
  persist()
}

// ---- Chat session helpers -----------------------------------------------

/** A local id that's unique within this browser session. */
export function newLocalId(prefix = 'chat'): string {
  return `${prefix}-${Date.now().toString(36)}-${(++_aid).toString(36)}`
}

/** Insert a new chat and make it the active chat. Returns the local chat id. */
export function addChat(sessionId: string, title = 'New chat'): string {
  const id = newLocalId('chat')
  const chat: Chat = {
    id,
    sessionId,
    title,
    messages: [],
    updatedAt: Date.now(),
  }
  state = { ...state, chats: [chat, ...state.chats] }
  emit()
  persist()
  return id
}

/** Update a single chat's fields (messages/title/sessionId/updatedAt). */
export function updateChat(id: string, patch: Partial<Omit<Chat, 'id'>>) {
  state = {
    ...state,
    chats: state.chats.map((c) => (c.id === id ? { ...c, ...patch } : c)),
  }
  emit()
  persist()
}

/** Append messages to a chat, bumping its updatedAt. */
export function appendChatMessages(id: string, messages: ChatMessage[]) {
  state = {
    ...state,
    chats: state.chats.map((c) =>
      c.id === id ? { ...c, messages: [...c.messages, ...messages], updatedAt: Date.now() } : c,
    ),
  }
  emit()
  persist()
}

/** Remove a chat entirely (from the UI; the server session is deleted too). */
export function removeChat(id: string) {
  state = { ...state, chats: state.chats.filter((c) => c.id !== id) }
  emit()
  persist()
}

/** Replace the whole chat list (e.g. after syncing titles from the server). */
export function setChats(chats: ChatList) {
  state = { ...state, chats }
  emit()
  persist()
}

/** Format a timestamp as `YYYY-MM-DD HH:MM:SS`. */
export function formatTs(ts: number | undefined | null): string {
  if (!ts) return '—'
  const d = new Date(ts)
  const pad = (n: number) => String(n).padStart(2, '0')
  return (
    `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ` +
    `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
  )
}

/**
 * React binding for the store. `getSnapshot` returns the shared immutable
 * state object, so this stays stable between mutations.
 */
export function useStore(): StoreState {
  return useSyncExternalStore(
    subscribe,
    getStore,
    getStore, // SSR: render the defaults, then hydrate from localStorage on mount
  )
}
