'use client'

import { useEffect, useState } from 'react'
import { api } from '@/lib/api'
import type { StatusResponse, WorkforceAgent } from '@/lib/types'
import Markdown from '../Markdown'

const SAMPLES: Record<string, string> = {
  coder: 'Write a Rust function that reverses a string by chars.',
  qa: 'Review this logic for bugs: loop from i=0 to len, push arr[i] to out, then pop.',
  analyst: 'Analyze these quarterly sales figures and name the top trend.',
  writer: 'Write a short, punchy product update announcing the Mosh workforce.',
  summarizer: 'Summarize in three bullets: Mosh is a Rust AI workforce OS that coordinates specialized agents.',
  translator: 'Translate "The Mosh brain coordinates a growing workforce" into French.',
  explainer: 'Explain how an AI agent workforce works, simply.',
  operator: 'Break down "prepare a weekly status report" into steps and execute the outline.',
  security: 'Audit this snippet for vulnerabilities: let cmd = format!("run {}", user_input); system(cmd).',
  docs: 'Extract the key points from: Mosh is a Rust-native AI workforce operating system.',
}

type ReplyState = { text: string; state: string; loading: boolean }

const EMPTY_REPLY: ReplyState = { text: '', state: '', loading: false }

export default function AgentsView() {
  const [status, setStatus] = useState<StatusResponse | { error: string } | null>(null)
  const [workforce, setWorkforce] = useState<WorkforceAgent[]>([])

  // Support test
  const [supMsg, setSupMsg] = useState('')
  const [support, setSupport] = useState<ReplyState>(EMPTY_REPLY)

  // Research
  const [resTopic, setResTopic] = useState('')
  const [resFocus, setResFocus] = useState('')
  const [resDepth, setResDepth] = useState('standard')
  const [research, setResearch] = useState<ReplyState>(EMPTY_REPLY)

  // Workforce
  const [wfActive, setWfActive] = useState<WorkforceAgent | null>(null)
  const [wfInput, setWfInput] = useState('')
  const [wf, setWf] = useState<ReplyState>(EMPTY_REPLY)

  useEffect(() => {
    let cancelled = false
    ;(async () => {
      try {
        const [s, a] = await Promise.all([api.status(), api.listAgents()])
        if (cancelled) return
        setStatus(s)
        // agents is [support, research, { workforce: [...] }]
        const roster = a.agents.find((x) => x.workforce)?.workforce || []
        setWorkforce(roster)
      } catch (e) {
        if (cancelled) return
        setStatus({ error: e instanceof Error ? e.message : String(e) })
      }
    })()
    return () => {
      cancelled = true
    }
  }, [])

  async function testSupport() {
    const msg = supMsg.trim()
    if (!msg || support.loading) return
    setSupport({ text: '', state: 'Thinking…', loading: true })
    try {
      const r = await api.testSupport(msg)
      const state =
        r.sent === true
          ? 'Sent to ' + r.wa_id + ' via WhatsApp'
          : r.sent === false
            ? 'Reply generated, sending failed'
            : 'Reply generated (test mode)'
      setSupport({ text: r.reply, state, loading: false })
    } catch (e) {
      setSupport({
        text: '⚠ ' + (e instanceof Error ? e.message : String(e)),
        state: 'error',
        loading: false,
      })
    }
  }

  async function runResearch() {
    const topic = resTopic.trim()
    if (!topic || research.loading) return
    setResearch({ text: '', state: 'Compiling report…', loading: true })
    try {
      const r = await api.runResearch(topic, resFocus.trim(), resDepth)
      setResearch({ text: r.report, state: 'done', loading: false })
    } catch (e) {
      setResearch({
        text: '⚠ ' + (e instanceof Error ? e.message : String(e)),
        state: 'error',
        loading: false,
      })
    }
  }

  function selectWf(a: WorkforceAgent) {
    setWfActive(a)
    setWf(EMPTY_REPLY)
  }

  async function runWf() {
    if (!wfActive || wf.loading) return
    const input = wfInput.trim()
    if (!input) return
    setWf({ text: '', state: wfActive.name + ' is working…', loading: true })
    try {
      const r = await api.runAgent(wfActive.id, input)
      setWf({ text: r.reply, state: 'done', loading: false })
    } catch (e) {
      setWf({
        text: '⚠ ' + (e instanceof Error ? e.message : String(e)),
        state: 'error',
        loading: false,
      })
    }
  }

  function fillSample() {
    if (wfActive && SAMPLES[wfActive.id]) setWfInput(SAMPLES[wfActive.id])
  }

  const agents = status && 'agents' in status ? status.agents : null
  const supportOn = agents?.support?.enabled
  const researchOn = agents?.research?.enabled

  return (
    <div className="view" style={{ overflowY: 'auto' }}>
      <div className="split">
        {/* left: status + workforce */}
        <div className="col">
          <div className="card">
            <h3>Agent status</h3>
            <div className="status-grid">
              <div className="stat">
                <div className="k">Support</div>
                <div className="v" style={{ color: supportOn ? 'var(--success)' : 'var(--danger)' }}>
                  {supportOn ? 'ONLINE' : 'OFFLINE'}
                </div>
              </div>
              <div className="stat">
                <div className="k">Research</div>
                <div className="v" style={{ color: researchOn ? 'var(--success)' : 'var(--danger)' }}>
                  {researchOn ? 'ONLINE' : 'OFFLINE'}
                </div>
              </div>
              <div className="stat">
                <div className="k">Conversations</div>
                <div className="v">{agents?.support?.conversations ?? '—'}</div>
              </div>
              <div className="stat">
                <div className="k">Research queries</div>
                <div className="v">{agents?.research?.queries ?? '—'}</div>
              </div>
            </div>
            {status && 'error' in status && (
              <p style={{ fontSize: 12, color: 'var(--danger)', marginTop: 10 }}>⚠ {status.error}</p>
            )}
          </div>

          <div
            className="card"
            style={{
              marginTop: 14,
              flex: 1,
              display: 'flex',
              flexDirection: 'column',
              minHeight: 0,
            }}
          >
            <h3>Full workforce · {workforce.length} agents</h3>
            <div className="grid">
              {workforce.map((a) => (
                <button
                  key={a.id}
                  type="button"
                  className={`wf-card${wfActive?.id === a.id ? ' active' : ''}`}
                  onClick={() => selectWf(a)}
                >
                  <div className="wf-name">{a.name}</div>
                  <div className="wf-role">{a.role}</div>
                  <div className="wf-desc">{a.description}</div>
                </button>
              ))}
            </div>

            {wfActive && (
              <div style={{ marginTop: 12, display: 'flex', flexDirection: 'column', gap: 8 }}>
                <div className="row">
                  <b style={{ fontSize: 14 }}>{wfActive.name}</b>
                  <span className="tag">{wfActive.id}</span>
                  <span className="tag" style={{ marginLeft: 'auto' }}>
                    {wf.state}
                  </span>
                </div>
                <textarea
                  value={wfInput}
                  onChange={(e) => setWfInput(e.target.value)}
                  placeholder={'Type a task for ' + wfActive.name + '…'}
                  style={{ minHeight: 70 }}
                />
                <div className="row">
                  <button className="btn" onClick={runWf} disabled={wf.loading}>
                    Run agent
                  </button>
                  <button className="btn ghost" onClick={fillSample}>
                    Fill sample
                  </button>
                </div>
                {(wf.text || wf.loading) && (
                  <div
                    className={`reply${wf.state === 'error' ? ' error' : ''}`}
                    style={{ maxHeight: 220 }}
                  >
                    {wf.text || (wf.loading ? 'The agent is thinking…' : '')}
                  </div>
                )}
              </div>
            )}
          </div>
        </div>

        {/* right: testers */}
        <div className="col">
          <div className="card">
            <h3>Support agent test</h3>
            <textarea
              value={supMsg}
              onChange={(e) => setSupMsg(e.target.value)}
              placeholder="Type a customer message to test the support agent…"
              style={{ marginBottom: 8 }}
            />
            <div className="row">
              <button className="btn" onClick={testSupport} disabled={support.loading || !supMsg.trim()}>
                {support.loading ? 'Generating…' : 'Generate reply'}
              </button>
              {support.state && <span className="tag">{support.state}</span>}
            </div>
            <div
              className={`reply${!support.text ? ' empty' : ''}${
                support.loading && !support.text ? ' loading' : ''
              }${support.state === 'error' ? ' error' : ''}`}
              style={{ marginTop: 10, minHeight: 90 }}
            >
              {support.text ? (
                <Markdown>{support.text}</Markdown>
              ) : (
                (support.loading ? 'The agent is thinking…' : 'The agent’s reply will appear here.')
              )}
            </div>
          </div>

          <div
            className="card"
            style={{
              marginTop: 14,
              flex: 1,
              display: 'flex',
              flexDirection: 'column',
              minHeight: 0,
            }}
          >
            <h3>Research agent</h3>
            <input
              value={resTopic}
              onChange={(e) => setResTopic(e.target.value)}
              placeholder="Topic or question to research…"
            />
            <div className="row" style={{ marginTop: 8 }}>
              <input
                value={resFocus}
                onChange={(e) => setResFocus(e.target.value)}
                placeholder="Focus (optional)"
              />
              <select
                value={resDepth}
                onChange={(e) => setResDepth(e.target.value)}
                style={{ width: 'auto' }}
              >
                <option value="brief">Brief</option>
                <option value="standard">Standard</option>
                <option value="deep">Deep</option>
              </select>
            </div>
            <div className="row" style={{ marginTop: 8 }}>
              <button className="btn" onClick={runResearch} disabled={research.loading || !resTopic.trim()}>
                {research.loading ? 'Researching…' : 'Research'}
              </button>
              {research.state && <span className="tag">{research.state}</span>}
            </div>
            <div
              className={`reply${!research.text ? ' empty' : ''}${
                research.loading && !research.text ? ' loading' : ''
              }${research.state === 'error' ? ' error' : ''}`}
              style={{ marginTop: 10 }}
            >
              {research.text ||
                (research.loading
                  ? 'The research agent is compiling a report…'
                  : 'The research report will appear here.')}
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
