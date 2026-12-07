'use client'

import { useStore, formatTs, resetUsage } from '@/lib/store'
import { IconCheck } from '../icons'

function uptime(start: number, now: number): string {
  let sec = Math.max(0, Math.floor((now - start) / 1000))
  const h = Math.floor(sec / 3600)
  sec -= h * 3600
  const m = Math.floor(sec / 60)
  sec -= m * 60
  const parts: string[] = []
  if (h) parts.push(`${h}h`)
  if (m) parts.push(`${m}m`)
  parts.push(`${sec}s`)
  return parts.join(' ')
}

export default function UsageView() {
  const store = useStore()
  const u = store.usage
  const now = Date.now()

  const stats = [
    { k: 'Chats sent', v: u.chatsSent },
    { k: 'Words received', v: u.wordsReceived },
    { k: 'Integrations proposed', v: u.integrationsProposed },
    { k: 'Approved', v: u.integrationsApproved },
    { k: 'Cancelled', v: u.integrationsCancelled },
    { k: 'Pipeline steps', v: u.pipelineSteps },
    { k: 'Agents integrated', v: u.agentsIntegrated.length },
    { k: 'Tools integrated', v: u.toolsIntegrated.length },
    { k: 'Scenario tests', v: u.scenarioTests.length },
  ]

  return (
    <div className="view" style={{ padding: 16, overflowY: 'auto' }}>
      <div className="card" style={{ marginBottom: 14 }}>
        <div className="row" style={{ marginBottom: 12 }}>
          <h3 style={{ margin: 0 }}>My usage</h3>
          <span className="tag" style={{ marginLeft: 'auto' }}>
            {uptime(u.sessionStart, now)} this session
          </span>
          <button className="btn danger" onClick={resetUsage} style={{ whiteSpace: 'nowrap' }}>
            Reset usage
          </button>
        </div>
        <p style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 12 }}>
          Local counters and demo rosters — everything you did in this console, with no auth. The
          integrated rosters are the agents and tools Mosh built with you through the ask-first
          flow; they persist across refreshes.
        </p>
        <div className="status-grid">
          {stats.map((s) => (
            <div className="stat" key={s.k}>
              <div className="k">{s.k}</div>
              <div className="v">{s.v}</div>
            </div>
          ))}
        </div>
        <div className="row" style={{ marginTop: 12, fontSize: 11, color: 'var(--faint)' }}>
          Last activity: {formatTs(u.lastActive)}
        </div>
      </div>

      <div className="split" style={{ overflow: 'visible' }}>
        <div className="col" style={{ overflow: 'visible' }}>
          <div className="card">
            <h3>Integrated agents · {u.agentsIntegrated.length}</h3>
            {u.agentsIntegrated.length === 0 ? (
              <p style={{ fontSize: 12, color: 'var(--faint)' }}>
                No agents integrated yet. Go to Chat and ask Mosh to build one, or use the
                <b> Agent</b> button.
              </p>
            ) : (
              <div className="grid">
                {u.agentsIntegrated.map((a) => (
                  <div key={a.id} className="wf-card">
                    <div className="wf-ico">
                      <IconCheck />
                    </div>
                    <div className="wf-name">{a.name}</div>
                    {a.role && <div className="wf-role">{a.role}</div>}
                    {a.description && <div className="wf-desc">{a.description}</div>}
                    <div className="wf-desc" style={{ marginTop: 6 }}>
                      integrated {formatTs(a.ts)}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="card" style={{ marginTop: 14 }}>
            <h3>Integrated tools · {u.toolsIntegrated.length}</h3>
            {u.toolsIntegrated.length === 0 ? (
              <p style={{ fontSize: 12, color: 'var(--faint)' }}>
                No tools integrated yet. Ask Mosh to integrate a tool, or use the <b>Tool</b> button
                in Chat.
              </p>
            ) : (
              <div className="grid">
                {u.toolsIntegrated.map((t) => (
                  <div key={t.id} className="wf-card">
                    <div className="wf-ico">
                      <IconCheck />
                    </div>
                    <div className="wf-name">{t.name}</div>
                    {t.category && <div className="wf-role">{t.category}</div>}
                    <div className="wf-desc">integrated {formatTs(t.ts)}</div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>

        <div className="col" style={{ overflow: 'visible' }}>
          <div
            className="card"
            style={{ flex: 1, display: 'flex', flexDirection: 'column', minHeight: 0 }}
          >
            <h3>Scenario tests · {u.scenarioTests.length}</h3>
            {u.scenarioTests.length === 0 ? (
              <p style={{ fontSize: 12, color: 'var(--faint)' }}>
                No scenario tests yet. Test an integrated agent from its build card in Chat.
              </p>
            ) : (
              <div className="list" style={{ maxHeight: 360 }}>
                {u.scenarioTests.map((t, i) => (
                  <div key={i} className="list-item">
                    <div className="li-head">
                      <span className="li-name">{t.agent}</span>
                      <span className="li-cat">{formatTs(t.ts)}</span>
                    </div>
                    <div className="li-desc">Input: {t.input}</div>
                    <div className="li-desc" style={{ marginTop: 4, color: 'var(--text)' }}>
                      {t.reply}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}
