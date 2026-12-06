import { reactive } from 'vue'

// ---------------------------------------------------------------------------
// Persisted reactive store. Everything the console remembers lives here and is
// written to localStorage, so the server URL, the auth token (added later) and
// the full activity log survive a refresh.
//
// The activity log is the foundation for "who did what when". Today every
// action is recorded with the local user (or whatever name is set here). When
// real auth lands, the `user` field is populated from the authenticated
// session and the existing log/view keep working unchanged.
// ---------------------------------------------------------------------------

const KEY = 'mosh-console-store-v1'

export const store = reactive({
  // The Mosh server base URL, e.g. http://localhost:8080
  serverUrl: 'http://localhost:8080',
  // Auth token — empty until auth is wired in. api.js attaches it as a
  // bearer header automatically when present.
  token: '',
  // Who is acting. Defaults to "local"; set to a name, or later pulled from
  // the authenticated session.
  user: 'local',
  // Activity log: newest first. {id, ts, user, action, target, summary}
  activity: [],
  // Connection status snapshot from /api/status
  serverStatus: null,
  lastCheck: 0,
})

let _aid = 0

function persist() {
  try {
    localStorage.setItem(
      KEY,
      JSON.stringify({
        serverUrl: store.serverUrl,
        token: store.token,
        user: store.user,
        activity: store.activity,
      }),
    )
  } catch {
    /* storage may be unavailable; ignore */
  }
}

function load() {
  try {
    const raw = localStorage.getItem(KEY)
    if (raw) {
      const data = JSON.parse(raw)
      if (typeof data.serverUrl === 'string') store.serverUrl = data.serverUrl
      if (typeof data.token === 'string') store.token = data.token
      if (typeof data.user === 'string' && data.user) store.user = data.user
      if (Array.isArray(data.activity)) store.activity = data.activity
    }
  } catch {
    /* corrupt storage; ignore */
  }
  if (!Array.isArray(store.activity)) store.activity = []
}

load()

// Persist whenever the persistent fields change.
export function saveConfig() {
  persist()
}

// Record one action in the activity log. Called by api.js for every mutating
// request so the Activity tab always reflects what happened.
export function recordActivity({ action, target = '', summary = '', user }) {
  const entry = {
    id: ++_aid,
    ts: Date.now(),
    user: user || store.user || 'local',
    action,
    target,
    summary: summary || '',
  }
  store.activity.unshift(entry)
  // Cap the log so localStorage stays small.
  if (store.activity.length > 1000) store.activity.length = 1000
  persist()
}

export function clearActivity() {
  store.activity = []
  persist()
}

export function formatTs(ts) {
  if (!ts) return '—'
  const d = new Date(ts)
  const pad = (n) => String(n).padStart(2, '0')
  return (
    `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ` +
    `${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
  )
}
