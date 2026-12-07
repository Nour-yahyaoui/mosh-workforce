'use client'

import { useEffect, useRef, useState } from 'react'
import { streamChat } from '@/lib/api'
import { recordActivity, recordUsage, useStore } from '@/lib/store'
import {
  cancelMessage,
  detectIntent,
  pickAgent,
  pickTool,
  PIPELINE,
  scenarioTest,
  type BuildKind,
  type LogLine,
  type PipelineStage,
} from '@/lib/build'
import { IconBolt, IconCheck, IconDownload } from '../icons'
import Markdown from '../Markdown'

type StreamStatus = 'streaming' | 'done' | 'error'

type Selected = {
  id: string
  name: string
  role?: string
  description?: string
  category?: string
}

type TestState = {
  input: string
  reply: string
  state: 'idle' | 'running' | 'done'
}

type BuildState = {
  kind: BuildKind
  scenario: string
  selected: Selected
  stage: PipelineStage
  log: LogLine[]
  progress: number
  proposalWhy: string[]
  test: TestState
  error?: string
}

type Message = {
  id: number
  role: 'user' | 'assistant'
  text?: string
  status?: StreamStatus
  build?: BuildState
}

let _mid = 0
let _lid = 0

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

// Progress ranges (%) covered by each pipeline stage.
const STAGE_RANGE: Record<PipelineStage, [number, number]> = {
  proposal: [0, 0],
  think: [0, 20],
  download: [20, 50],
  integrate: [50, 80],
  verify: [80, 100],
  ready: [100, 100],
  cancelled: [0, 0],
}

const STAGE_ORDER: PipelineStage[] = ['think', 'download', 'integrate', 'verify']

export default function ChatView() {
  const store = useStore()
  const [messages, setMessages] = useState<Message[]>([])
  const [input, setInput] = useState('')
  const [busy, setBusy] = useState(false)
  const messagesEl = useRef<HTMLDivElement>(null)
  const cancelRef = useRef<(() => void) | null>(null)
  const frameRef = useRef<number | null>(null)
  // Abort flags for in-flight pipelines, keyed by message id.
  const ctrlRef = useRef<Map<number, { aborted: boolean }>>(new Map())
  // Latest messages, so async pipeline loops read fresh state instead of a
  // stale closure.
  const messagesRef = useRef<Message[]>([])
  useEffect(() => {
    messagesRef.current = messages
  }, [messages])
  // Latest usage, so counters increment accurately inside async loops.
  const usageRef = useRef(store.usage)
  useEffect(() => {
    usageRef.current = store.usage
  }, [store.usage])

  const requestScroll = () => {
    if (frameRef.current != null) return
    frameRef.current = requestAnimationFrame(() => {
      frameRef.current = null
      const el = messagesEl.current
      if (el) el.scrollTop = el.scrollHeight
    })
  }

  useEffect(() => {
    return () => {
      if (frameRef.current != null) cancelAnimationFrame(frameRef.current)
      cancelRef.current?.()
      ctrlRef.current.forEach((c) => (c.aborted = true))
    }
  }, [])

  // ---- helpers to mutate a single message --------------------------------

  const patchMessage = (id: number, patch: Partial<Message>) =>
    setMessages((prev) => prev.map((m) => (m.id === id ? { ...m, ...patch } : m)))

  const patchBuild = (id: number, patch: Partial<BuildState>) =>
    setMessages((prev) =>
      prev.map((m) =>
        m.id === id && m.build ? { ...m, build: { ...m.build, ...patch } } : m,
      ),
    )

  const addLog = (id: number, stage: PipelineStage, kind: LogLine['kind'], text: string) => {
    const m = messagesRef.current.find((x) => x.id === id)
    if (!m?.build) return
    const line: LogLine = { id: ++_lid, stage, kind, text, at: Date.now() }
    patchBuild(id, { stage, log: [...m.build.log, line].slice(-60) })
  }

  // ---- free streaming chat (real server) ---------------------------------

  function sendFreeChat(text: string) {
    setInput('')
    setBusy(true)

    const userId = ++_mid
    const assistantId = ++_mid
    recordUsage({ chatsSent: usageRef.current.chatsSent + 1 })
    recordActivity({ action: 'chat.send', target: 'chat', summary: text })

    setMessages((prev) => [
      ...prev,
      { id: userId, role: 'user', text },
      { id: assistantId, role: 'assistant', text: '', status: 'streaming' },
    ])
    requestScroll()

    let pending = ''
    let raf: number | null = null
    let words = 0
    const flush = () => {
      raf = null
      if (!pending) return
      const chunk = pending
      pending = ''
      setMessages((prev) =>
        prev.map((m) => (m.id === assistantId ? { ...m, text: (m.text || '') + chunk } : m)),
      )
      requestScroll()
    }

    cancelRef.current = streamChat(text, {
      onWord(word) {
        if (!word) return
        pending += word
        words += 1
        if (raf == null) raf = requestAnimationFrame(flush)
      },
      onDone() {
        if (raf != null) cancelAnimationFrame(raf)
        raf = null
        const rest = pending
        pending = ''
        setMessages((prev) =>
          prev.map((m) =>
            m.id === assistantId ? { ...m, text: (m.text || '') + rest, status: 'done' } : m,
          ),
        )
        if (words) recordUsage({ wordsReceived: usageRef.current.wordsReceived + words })
        requestScroll()
        setBusy(false)
        cancelRef.current = null
      },
      onError(err) {
        if (raf != null) cancelAnimationFrame(raf)
        raf = null
        pending = ''
        setMessages((prev) =>
          prev.map((m) =>
            m.id === assistantId
              ? { ...m, text: (m.text ? m.text + '\n' : '') + '⚠ ' + err, status: 'error' }
              : m,
          ),
        )
        setBusy(false)
        cancelRef.current = null
      },
    })
  }

  // ---- guided integration flow (ask-first, then step-by-step) ------------

  function startBuild(text: string, kind: BuildKind, scenario: string) {
    setInput('')
    setBusy(true)

    const userId = ++_mid
    const assistantId = ++_mid
    const selected: Selected =
      kind === 'agent'
        ? (() => {
            const a = pickAgent(scenario)
            return { id: a.id, name: a.name, role: a.role, description: a.description }
          })()
        : (() => {
            const t = pickTool(scenario)
            return { id: t.id, name: t.name, category: t.category }
          })()

    const why =
      kind === 'agent'
        ? [
            `Role: ${selected.role || 'Specialized agent'}`,
            selected.description || 'A brain-powered workforce agent.',
            'Brain-connected: routed through the Mosh leader brain.',
          ]
        : [
            `Category: ${selected.category || 'Utility'}`,
            'A registered Mosh tool with a typed parameter schema.',
            'Callable on demand from the console or the brain.',
          ]

    const build: BuildState = {
      kind,
      scenario,
      selected,
      stage: 'proposal',
      log: [],
      progress: 0,
      proposalWhy: why,
      test: { input: '', reply: '', state: 'idle' },
    }

    recordUsage({ integrationsProposed: usageRef.current.integrationsProposed + 1 })
    recordActivity({ action: `build.${kind}.propose`, target: selected.id, summary: scenario })

    setMessages((prev) => [
      ...prev,
      { id: userId, role: 'user', text },
      { id: assistantId, role: 'assistant', build },
    ])
    requestScroll()
  }

  async function approveBuild(id: number) {
    const msg = messages.find((m) => m.id === id)
    const build = msg?.build
    if (!build || build.stage !== 'proposal') return

    const ctrl = { aborted: false }
    ctrlRef.current.set(id, ctrl)

    recordUsage({ integrationsApproved: usageRef.current.integrationsApproved + 1 })
    recordActivity({ action: `build.${build.kind}.approve`, target: build.selected.id, summary: build.scenario })

    for (const def of PIPELINE) {
      if (ctrl.aborted) break
      patchBuild(id, { stage: def.stage })
      const [start, end] = STAGE_RANGE[def.stage]
      const stepCount = def.hints.length
      for (let i = 0; i < stepCount; i++) {
        if (ctrl.aborted) break
        const prog = Math.round(start + ((end - start) * (i + 1)) / stepCount)
        patchBuild(id, { progress: prog })
        addLog(id, def.stage, 'think', def.hints[i])
        recordUsage({ pipelineSteps: usageRef.current.pipelineSteps + 1 })
        recordActivity({
          action: `build.${build.kind}.${def.stage}`,
          target: build.selected.id,
          summary: def.hints[i],
        })
        await sleep(520)
      }
    }

    ctrlRef.current.delete(id)
    if (ctrl.aborted) return

    // Verify the picked item into the demo roster.
    const t = scenarioTest(build.selected.name, build.kind)
    patchBuild(id, {
      stage: 'ready',
      progress: 100,
      test: { input: t.input, reply: t.reply, state: 'idle' },
    })
    recordActivity({ action: `build.${build.kind}.ready`, target: build.selected.id, summary: build.selected.name })
    if (build.kind === 'agent') {
      recordUsage({
        agentsIntegrated: [
          { id: build.selected.id, name: build.selected.name, role: build.selected.role || '', description: build.selected.description || '', ts: Date.now() },
          ...usageRef.current.agentsIntegrated,
        ].slice(0, 50),
      })
    } else {
      recordUsage({
        toolsIntegrated: [
          { id: build.selected.id, name: build.selected.name, category: build.selected.category || '', ts: Date.now() },
          ...usageRef.current.toolsIntegrated,
        ].slice(0, 50),
      })
    }
    setBusy(false)
    requestScroll()
  }

  function cancelBuild(id: number) {
    const ctrl = ctrlRef.current.get(id)
    if (ctrl) ctrl.aborted = true
    const msg = messages.find((m) => m.id === id)
    const build = msg?.build
    if (!build) return
    ctrlRef.current.delete(id)
    patchBuild(id, { stage: 'cancelled' })
    recordUsage({ integrationsCancelled: usageRef.current.integrationsCancelled + 1 })
    recordActivity({ action: `build.${build.kind}.cancel`, target: build.selected.id, summary: build.scenario })
    addLog(id, 'cancelled', 'warn', cancelMessage(build.kind, build.selected.name))
    setBusy(false)
    requestScroll()
  }

  async function runTest(id: number) {
    const msg = messages.find((m) => m.id === id)
    const build = msg?.build
    if (!build || build.test.state !== 'idle') return
    patchBuild(id, { test: { ...build.test, state: 'running', reply: '' } })
    recordActivity({ action: `build.${build.kind}.test`, target: build.selected.id, summary: build.test.input })
    await sleep(900)
    const ctrl = ctrlRef.current.get(id)
    if (ctrl?.aborted) return
    patchBuild(id, { test: { ...build.test, state: 'done', reply: build.test.reply } })
    recordUsage({
      scenarioTests: [
        { agent: build.selected.name, input: build.test.input, reply: build.test.reply, ts: Date.now() },
        ...usageRef.current.scenarioTests,
      ].slice(0, 50),
    })
    requestScroll()
  }

  // ---- dispatch -----------------------------------------------------------

  function handleSend(text: string) {
    if (!text || busy) return
    const intent = detectIntent(text)
    if (intent) {
      startBuild(text, intent.kind, intent.scenario)
    } else {
      sendFreeChat(text)
    }
  }

  function send() {
    handleSend(input.trim())
  }

  function quickBuild(kind: BuildKind) {
    const text =
      kind === 'agent' ? 'Integrate an agent for my workforce' : 'Integrate a tool for my workspace'
    handleSend(text)
  }

  // ---- render -------------------------------------------------------------

  return (
    <div className="view" style={{ padding: 0 }}>
      <div className="messages" ref={messagesEl} style={{ padding: '16px 18px' }}>
        {messages.map((m) =>
          m.build ? (
            <BuildCard
              key={m.id}
              message={m}
              onApprove={approveBuild}
              onCancel={cancelBuild}
              onTest={runTest}
            />
          ) : (
            <div key={m.id} className={`msg ${m.role}`}>
              <div className="who">{m.role === 'user' ? 'YOU' : 'MOSH'}</div>
              <div
                className={`bubble${
                  m.status === 'streaming' && !m.text ? ' typing' : ''
                }${m.status === 'streaming' ? ' plain' : ''}`}
              >
                {m.status === 'streaming' && !m.text ? (
                  <>
                    <span />
                    <span />
                    <span />
                  </>
                ) : m.status === 'streaming' ? (
                  m.text
                ) : (
                  <Markdown>{m.text || ''}</Markdown>
                )}
              </div>
            </div>
          ),
        )}
        {messages.length === 0 && (
          <div className="reply empty" style={{ margin: 'auto' }}>
            Ask Mosh anything — or build an agent or tool. Mosh always asks before it
            integrates anything, then walks you through each step live.
          </div>
        )}
      </div>

      <div className="composer" style={{ padding: '12px 18px 16px' }}>
        <textarea
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="Ask Mosh, or say e.g. “integrate a data analyst agent”…"
          onKeyDown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey) {
              e.preventDefault()
              send()
            }
          }}
        />
        <div style={{ display: 'flex', flexDirection: 'column', gap: 6, alignItems: 'stretch' }}>
          <button
            className="btn ghost"
            onClick={() => quickBuild('agent')}
            disabled={busy}
            title="Start an ask-first agent integration"
            style={{ padding: '7px 10px', fontSize: 11, whiteSpace: 'normal' }}
          >
            <IconBolt /> Agent
          </button>
          <button
            className="btn ghost"
            onClick={() => quickBuild('tool')}
            disabled={busy}
            title="Start an ask-first tool integration"
            style={{ padding: '7px 10px', fontSize: 11, whiteSpace: 'normal' }}
          >
            <IconBolt /> Tool
          </button>
          <button className="btn" onClick={send} disabled={busy || !input.trim()}>
            Send
          </button>
        </div>
      </div>
    </div>
  )
}

// ---- build card -----------------------------------------------------------

function BuildCard({
  message,
  onApprove,
  onCancel,
  onTest,
}: {
  message: Message
  onApprove: (id: number) => void
  onCancel: (id: number) => void
  onTest: (id: number) => void
}) {
  const b = message.build!
  const stageLabel: Record<PipelineStage, string> = {
    proposal: 'Proposal',
    think: 'Thinking',
    download: 'Downloading',
    integrate: 'Integrating',
    verify: 'Verifying',
    ready: 'Ready',
    cancelled: 'Cancelled',
  }
  const stageState = (s: PipelineStage): 'done' | 'active' | 'pending' => {
    if (b.stage === 'cancelled') {
      return s === STAGE_ORDER[0] ? 'pending' : 'pending'
    }
    if (b.stage === 'ready') return 'done'
    const cur = STAGE_ORDER.indexOf(b.stage)
    const idx = STAGE_ORDER.indexOf(s)
    if (idx < cur) return 'done'
    if (idx === cur) return 'active'
    return 'pending'
  }

  return (
    <div className="msg assistant" style={{ maxWidth: '92%', width: '100%' }}>
      <div className="who">MOSH · BUILD</div>
      <div className="bubble" style={{ padding: 0, background: 'transparent', border: 'none' }}>
        {/* header */}
        <div className="build-head">
          <div className="row" style={{ marginBottom: 4 }}>
            <span className={`stage-badge stage-${b.stage}`}>{stageLabel[b.stage]}</span>
            <span className="tag" style={{ fontFamily: 'var(--mono)' }}>{b.kind}</span>
            <span className="tag" style={{ marginLeft: 'auto' }}>{b.progress}%</span>
          </div>

          {/* progress bar */}
          <div className="progress">
            <div className="progress-bar" style={{ width: b.progress + '%' }} />
          </div>
        </div>

        {/* proposal (ask-first) */}
        {b.stage === 'proposal' && (
          <div className="build-proposal">
            <div className="build-title">
              <b>{b.selected.name}</b>
              {b.selected.role && <span className="tag">{b.selected.role}</span>}
              {b.selected.category && <span className="tag">{b.selected.category}</span>}
            </div>
            {b.selected.description && (
              <p className="build-desc">{b.selected.description}</p>
            )}
            <ul className="build-why">
              {b.proposalWhy.map((w, i) => (
                <li key={i}>{w}</li>
              ))}
            </ul>
            <p className="build-ask">
              Shall I download and integrate the <b>{b.selected.name}</b> {b.kind}? I won't do
              anything until you approve.
            </p>
            <div className="row" style={{ marginTop: 8 }}>
              <button className="btn" onClick={() => onApprove(message.id)}>
                <IconCheck /> Approve &amp; integrate
              </button>
              <button className="btn danger" onClick={() => onCancel(message.id)}>
                Cancel
              </button>
            </div>
          </div>
        )}

        {/* pipeline stages */}
        {b.stage !== 'proposal' && (
          <div className="build-stages">
            <div className="stage-list">
              {STAGE_ORDER.map((s) => (
                <div key={s} className={`stage-row stage-${stageState(s)}`}>
                  <span className="stage-ico">
                    {stageState(s) === 'done' ? <IconCheck /> : stageState(s) === 'active' ? <span className="dot-spin" /> : null}
                  </span>
                  <span className="stage-name">{stageLabel[s]}</span>
                </div>
              ))}
              {b.stage === 'ready' && (
                <div className="stage-row stage-done">
                  <span className="stage-ico"><IconCheck /></span>
                  <span className="stage-name">Ready</span>
                </div>
              )}
            </div>

            {/* live log */}
            <div className="build-log">
              {b.log.length === 0 && <div className="log-empty">Waiting to start…</div>}
              {b.log.map((l) => (
                <div key={l.id} className={`log-line log-${l.kind}`}>
                  <span className="log-kind">{l.stage}</span>
                  <span>{l.text}</span>
                </div>
              ))}
            </div>
          </div>
        )}

        {/* ready: scenario test */}
        {b.stage === 'ready' && (
          <div className="build-ready">
            <div className="row" style={{ marginBottom: 8 }}>
              <span className="tag" style={{ color: 'var(--success)', borderColor: 'var(--success)' }}>
                Integrated
              </span>
              <button className="btn ghost" onClick={() => onTest(message.id)} disabled={b.test.state !== 'idle'}>
                <IconDownload /> Test scenario
              </button>
            </div>
            {b.test.state === 'idle' && (
              <p className="build-ask" style={{ marginBottom: 0 }}>
                The <b>{b.selected.name}</b> is registered in your local roster. Run a scenario test
                to see it respond.
              </p>
            )}
            {b.test.state === 'running' && (
              <div className="reply loading" style={{ maxHeight: 160 }}>
                Running the scenario test…
              </div>
            )}
            {b.test.state === 'done' && (
              <div className="reply" style={{ maxHeight: 220 }}>
                <div style={{ fontSize: 11, color: 'var(--muted)', marginBottom: 6 }}>
                  Scenario: “{b.test.input}”
                </div>
                {b.test.reply}
              </div>
            )}
          </div>
        )}

        {b.stage === 'cancelled' && (
          <div className="build-cancelled">
            <div className="log-line log-warn">
              <span className="log-kind">cancelled</span>
              <span>{b.log[b.log.length - 1]?.text || 'Integration cancelled.'}</span>
            </div>
          </div>
        )}
      </div>
    </div>
  )
}
