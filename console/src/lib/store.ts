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

export type StoreState = {
  /** The Mosh server base URL, e.g. http://localhost:8080 */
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
}

let state: StoreState = {
  serverUrl: 'http://localhost:8080',
  token: '',
  user: 'local',
  activity: [],
  serverStatus: null,
  lastCheck: 0,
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
      if (typeof data.serverUrl === 'string') patch.serverUrl = data.serverUrl
      if (typeof data.token === 'string') patch.token = data.token
      if (typeof data.user === 'string' && data.user) patch.user = data.user
      if (Array.isArray(data.activity)) {
        patch.activity = data.activity
        // Keep activity ids unique across reloads.
        const maxId = data.activity.reduce((m, a) => Math.max(m, Number(a.id) || 0), 0)
        _aid = Math.max(_aid, maxId)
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
