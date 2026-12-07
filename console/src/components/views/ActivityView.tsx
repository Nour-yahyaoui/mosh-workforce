'use client'

import { useMemo, useState } from 'react'
import { clearActivity, formatTs, useStore } from '@/lib/store'

export default function ActivityView() {
  const store = useStore()
  const [filter, setFilter] = useState('')

  const rows = useMemo(() => {
    const f = filter.trim().toLowerCase()
    if (!f) return store.activity
    return store.activity.filter(
      (a) =>
        a.action.toLowerCase().includes(f) ||
        a.target.toLowerCase().includes(f) ||
        (a.summary && a.summary.toLowerCase().includes(f)) ||
        (a.user && a.user.toLowerCase().includes(f)),
    )
  }, [filter, store.activity])

  const counts = useMemo(() => {
    const c: Record<string, number> = {}
    for (const a of store.activity) c[a.action] = (c[a.action] || 0) + 1
    return Object.entries(c).sort((a, b) => b[1] - a[1])
  }, [store.activity])

  return (
    <div className="view" style={{ padding: 16 }}>
      <div className="card" style={{ marginBottom: 14 }}>
        <h3>Activity log · {store.activity.length} entries</h3>
        <p style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 12 }}>
          Every action you take against the server is recorded here with who did it and when. Today
          the actor is the configured user (defaults to <b>local</b>). When auth is wired in, the
          actor is taken from the authenticated session — this log and view keep working unchanged.
        </p>
        <div className="row">
          <input
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            placeholder="Filter by action, target, summary or user…"
          />
          <button className="btn danger" onClick={clearActivity} style={{ whiteSpace: 'nowrap' }}>
            Clear log
          </button>
        </div>
      </div>

      <div className="card" style={{ marginBottom: 14 }}>
        <h3>Action breakdown</h3>
        {counts.length ? (
          <div className="row" style={{ flexWrap: 'wrap', gap: 6 }}>
            {counts.map(([k, n]) => (
              <span key={k} className="tag" style={{ fontFamily: 'var(--mono)' }}>
                {k} · {n}
              </span>
            ))}
          </div>
        ) : (
          <p style={{ fontSize: 12, color: 'var(--faint)' }}>No actions recorded yet.</p>
        )}
      </div>

      <div className="table-wrap">
        <table className="act">
          <thead>
            <tr>
              <th>Time</th>
              <th>User</th>
              <th>Action</th>
              <th>Target</th>
              <th>Summary</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((a) => (
              <tr key={a.id}>
                <td className="ts">{formatTs(a.ts)}</td>
                <td className="user">{a.user}</td>
                <td className="action">{a.action}</td>
                <td>
                  <span className="tag">{a.target}</span>
                </td>
                <td className="summary" title={a.summary}>
                  {a.summary}
                </td>
              </tr>
            ))}
            {!rows.length && (
              <tr>
                <td
                  colSpan={5}
                  style={{ textAlign: 'center', color: 'var(--faint)', padding: 30 }}
                >
                  No matching activity.
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  )
}
