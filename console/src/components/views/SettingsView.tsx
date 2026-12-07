'use client'

import { useEffect, useState } from 'react'
import { api } from '@/lib/api'
import { updateConfig, useStore } from '@/lib/store'
import type { HealthResponse, StatusResponse } from '@/lib/types'

type TestResult = {
  health: HealthResponse
  model: string
  keys: number
  db: boolean
  agents: StatusResponse['agents']
}

export default function SettingsView({ onChanged }: { onChanged: () => void }) {
  const store = useStore()
  const [serverUrl, setServerUrl] = useState(store.serverUrl)
  const [token, setToken] = useState(store.token)
  const [user, setUser] = useState(store.user)
  const [testing, setTesting] = useState(false)
  const [testResult, setTestResult] = useState<TestResult | null>(null)
  const [testError, setTestError] = useState('')

  // Keep the fields in sync with the store when it is hydrated or changed
  // elsewhere (e.g. the Settings tab is reopened).
  useEffect(() => {
    setServerUrl(store.serverUrl)
    setToken(store.token)
    setUser(store.user)
  }, [store.serverUrl, store.token, store.user])

  function apply() {
    updateConfig({
      serverUrl: serverUrl.trim() || 'https://mosh-workforce.onrender.com',
      token: token.trim(),
      user: user.trim() || 'local',
    })
    onChanged()
  }

  async function test() {
    setTestResult(null)
    setTestError('')
    setTesting(true)
    // Save first so the test hits the configured URL / token.
    apply()
    try {
      const h = await api.health()
      const s = await api.status()
      setTestResult({
        health: h,
        model: s.model,
        keys: s.keys,
        db: s.db,
        agents: s.agents,
      })
    } catch (e) {
      setTestError(e instanceof Error ? e.message : String(e))
    } finally {
      setTesting(false)
    }
  }

  return (
    <div className="view" style={{ padding: 16 }}>
      <div style={{ maxWidth: 640 }}>
        <div className="card">
          <h3>Connection</h3>
          <div className="field">
            <label>Server URL</label>
            <input
              value={serverUrl}
              onChange={(e) => setServerUrl(e.target.value)}
              placeholder="https://mosh-workforce.onrender.com"
              onKeyDown={(e) => {
                if (e.key === 'Enter') apply()
              }}
            />
            <span className="hint">The base URL of the running Mosh server. All API calls go here.</span>
          </div>
          <div className="row">
            <button className="btn" onClick={apply}>
              Save
            </button>
            <button className="btn ghost" onClick={test} disabled={testing}>
              {testing ? 'Testing…' : 'Test connection'}
            </button>
          </div>
        </div>

        <div className="card" style={{ marginTop: 14 }}>
          <h3>Identity &amp; Auth</h3>
          <div className="field">
            <label>Display user</label>
            <input value={user} onChange={(e) => setUser(e.target.value)} placeholder="local" />
            <span className="hint">
              Recorded as the actor on every activity entry. Defaults to &quot;local&quot;. Later, when
              auth is wired in, this is replaced by the authenticated user from the session — the
              activity log and view stay the same.
            </span>
          </div>
          <div className="field">
            <label>Auth token (optional)</label>
            <input
              value={token}
              onChange={(e) => setToken(e.target.value)}
              type="password"
              placeholder="(not set)"
            />
            <span className="hint">
              Sent as an Authorization header on every request. Leave empty for now; populate it from
              the login response once auth is set up.
            </span>
          </div>
          <button className="btn" onClick={apply}>
            Save identity
          </button>
        </div>

        {testError && (
          <div className="card" style={{ marginTop: 14, borderColor: 'var(--danger)' }}>
            <h3 style={{ color: 'var(--danger)' }}>Connection failed</h3>
            <p style={{ color: 'var(--danger)', fontSize: 13 }}>{testError}</p>
          </div>
        )}

        {testResult && (
          <div className="card" style={{ marginTop: 14, borderColor: 'var(--success)' }}>
            <h3 style={{ color: 'var(--success)' }}>Connected</h3>
            <div className="status-grid">
              <div className="stat">
                <div className="k">Status</div>
                <div className="v">{testResult.health.status}</div>
              </div>
              <div className="stat">
                <div className="k">Model</div>
                <div className="v">{testResult.model}</div>
              </div>
              <div className="stat">
                <div className="k">Keys</div>
                <div className="v">{testResult.keys}</div>
              </div>
              <div className="stat">
                <div className="k">Database</div>
                <div className="v">{testResult.db ? 'NeonDB' : 'in-memory'}</div>
              </div>
              <div className="stat">
                <div className="k">Support</div>
                <div className="v">{testResult.agents.support.enabled ? 'ONLINE' : 'OFFLINE'}</div>
              </div>
              <div className="stat">
                <div className="k">Research</div>
                <div className="v">{testResult.agents.research.enabled ? 'ONLINE' : 'OFFLINE'}</div>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  )
}
