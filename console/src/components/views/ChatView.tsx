'use client'

import { useEffect, useRef, useState } from 'react'
import { api, streamChat } from '@/lib/api'
import {
  appendChatMessages,
  addChat,
  recordActivity,
  recordUsage,
  removeChat,
  useStore,
  updateChat,
  type ChatMessage,
} from '@/lib/store'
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
import { IconBolt, IconCheck, IconDownload, IconPlus, IconTrash } from '../icons'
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
  const chats = store.chats
  const [activeId, setActiveId] = useState<string | null>(chats[0]?.id ?? null)
  // Mobile: show the chat list as a full panel until the user opens a chat.
  const [showList, setShowList] = useState(false)
  const [creating, setCreating] = useState(false)
  const [syncing, setSyncing] = useState(false)

  // Keep the active id valid as chats come and go.
  const activeChat = chats.find((c) => c.id === activeId) ?? chats[0] ?? null
  const effectiveActiveId = activeChat?.id ?? null

  // On first mount, ensure there is at least one chat and sync titles from the
  // server so chats created on other devices show up.
  useEffect(() => {
    let cancelled = false
    async function init() {
      try {
        const { sessions } = await api.listSessions()
        if (cancelled) return
        // Merge: any server session we don't already have becomes a chat entry.
        const known = new Set(chats.map((c) => c.sessionId))
        const merged = [...chats]
        for (const s of sessions) {
          if (!known.has(s.id)) {
            merged.push({
              id: `chat-srv-${s.id}`,
              sessionId: s.id,
              title: s.title || 'New chat',
              messages: [],
              updatedAt: Date.now(),
            })
          }
        }
        merged.sort((a, b) => b.updatedAt - a.updatedAt)
        if (merged.length !== chats.length) {
          // setChats imported lazily via store update; use the helper.
          const { setChats } = await import('@/lib/store')
          if (!cancelled) setChats(merged)
        }
      } catch {
        /* server may be unreachable; keep local chats as-is */
      }
    }
    if (chats.length === 0 && !creating) {
      init()
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  async function newChat() {
    if (creating) return
    setCreating(true)
    try {
      const { session_id } = await api.createSession()
      const id = addChat(session_id, 'New chat')
      setActiveId(id)
      setShowList(false)
    } catch {
      // Fallback: create a chat with a local-only session id. The server will
      // still create a fresh session on the first message (session_id omitted).
      const id = addChat('', 'New chat')
      setActiveId(id)
      setShowList(false)
    } finally {
      setCreating(false)
    }
  }

  async function openChat(id: string) {
    const chat = chats.find((c) => c.id === id)
    if (!chat) return
    setActiveId(id)
    setShowList(false)
    // If this chat came from the server but has no locally-cached messages,
    // pull its messages so the history is shown.
    if (chat.messages.length === 0 && chat.sessionId) {
      try {
        const { messages } = await api.getSessionMessages(chat.sessionId)
        const mapped: ChatMessage[] = messages.map((m, i) => ({
          id: i + 1,
          role: m.role === 'user' ? 'user' : 'assistant',
          text: m.content,
          status: 'done' as const,
        }))
        if (mapped.length) appendChatMessages(id, mapped)
      } catch {
        /* ignore; a fresh send will still work */
      }
    }
  }

  async function deleteChat(id: string) {
    const chat = chats.find((c) => c.id === id)
    try {
      if (chat?.sessionId) await api.deleteSession(chat.sessionId)
    } catch {
      /* delete locally even if the server call fails */
    }
    removeChat(id)
    const remaining = store.chats.filter((c) => c.id !== id)
    if (activeId === id) setActiveId(remaining[0]?.id ?? null)
  }

  // Sync titles + ordering from the server after chats are used.
  useEffect(() => {
    if (!activeChat || activeChat.messages.length === 0) return
    let cancelled = false
    async function sync() {
      setSyncing(true)
      try {
        const { sessions } = await api.listSessions()
        if (cancelled) return
        const bySession = new Map(sessions.map((s) => [s.id, s]))
        for (const c of chats) {
          const s = c.sessionId ? bySession.get(c.sessionId) : undefined
          if (s && s.title && s.title !== c.title && s.title !== 'New chat') {
            updateChat(c.id, { title: s.title })
          }
        }
      } catch {
        /* ignore */
      } finally {
        if (!cancelled) setSyncing(false)
      }
    }
    sync()
    return () => {
      cancelled = true
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [activeChat?.messages.length])

  const listCount = chats.length

  return (
    <div className="view chat-view" style={{ padding: 0, display: 'flex', flexDirection: 'column', height: '100%', minHeight: 0 }}>
      {/* ---- Chat list panel (slides in on mobile, docked on desktop) ---- */}
      <aside className={`chat-list ${showList ? 'open' : ''}`} aria-hidden={!showList}>
        <div className="chat-list-head">
          <div className="chat-list-title">
            Chats
            {syncing && <span className="chat-sync">syncing…</span>}
          </div>
          <button className="btn sm" onClick={newChat} disabled={creating} title="New chat">
            <IconPlus /> New
          </button>
        </div>

        <div className="chat-list-items">
          {listCount === 0 && (
            <div className="chat-list-empty">No chats yet. Start a new one to begin.</div>
          )}
          {chats.map((c) => (
            <button
              key={c.id}
              className={`chat-item ${effectiveActiveId === c.id ? 'active' : ''}`}
              onClick={() => openChat(c.id)}
            >
              <span className="chat-item-main">
                <span className="chat-item-title">{c.title || 'New chat'}</span>
                <span className="chat-item-sub">
                  {c.messages.length} message{c.messages.length === 1 ? '' : 's'}
                </span>
              </span>
              <span
                className="chat-item-del"
                role="button"
                tabIndex={0}
                title="Delete chat"
                onClick={(e) => {
                  e.stopPropagation()
                  deleteChat(c.id)
                }}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' || e.key === ' ') {
                    e.stopPropagation()
                    e.preventDefault()
                    deleteChat(c.id)
                  }
                }}
              >
                <IconTrash />
              </span>
            </button>
          ))}
        </div>
      </aside>

      {/* ---- Overlay for the list on mobile ---- */}
      {showList && <div className="chat-overlay" onClick={() => setShowList(false)} />}

      {/* ---- Active chat + composer ---- */}
      <div className="chat-main" style={{ display: 'flex', flexDirection: 'column', minHeight: 0, flex: 1 }}>
        {effectiveActiveId ? (
          <>
            <header className="chat-header">
              <button
                className="icon-btn chat-menu-btn"
                onClick={() => setShowList((v) => !v)}
                aria-label="Toggle chat list"
              >
                <span className="hamburger" />
                <span className="hamburger" />
                <span className="hamburger" />
              </button>
              <div className="chat-header-title">{activeChat?.title || 'New chat'}</div>
              <button className="icon-btn" onClick={newChat} aria-label="New chat" title="New chat">
                <IconPlus />
              </button>
            </header>
            <ChatSession chatId={effectiveActiveId} sessionId={activeChat?.sessionId || ''} />
          </>
        ) : (
          <EmptyChat onNew={newChat} />
        )}
      </div>
    </div>
  )
}

function EmptyChat({ onNew }: { onNew: () => void }) {
  return (
    <div className="chat-empty">
      <div className="chat-empty-inner">
        <div className="chat-empty-emoji">💬</div>
        <h2>Start a chat</h2>
        <p>
          Each chat is a separate, saved session. Mosh keeps its own context per chat, so a new
          chat always starts clean and never mixes in an old conversation.
        </p>
        <button className="btn" onClick={onNew}>
          <IconPlus /> New chat
        </button>
      </div>
    </div>
  )
}

// ---- one chat session ----------------------------------------------------

function ChatSession({ chatId, sessionId }: { chatId: string; sessionId: string }) {
  const store = useStore()
  const chat = store.chats.find((c) => c.id === chatId)
  const messages: ChatMessage[] = chat?.messages ?? []
  // Keep the latest chat in a ref so streaming callbacks read fresh messages
  // even though they fire after this render's closure has gone stale.
  const chatRef = useRef(chat)
  useEffect(() => {
    chatRef.current = chat
  }, [chat])

  const [input, setInput] = useState('')
  const [busy, setBusy] = useState(false)
  const messagesEl = useRef<HTMLDivElement>(null)
  const cancelRef = useRef<(() => void) | null>(null)
  const frameRef = useRef<number | null>(null)
  // Abort flags for in-flight pipelines, keyed by message id.
  const ctrlRef = useRef<Map<number, { aborted: boolean }>>(new Map())
  // Local message counter — scoped per session, so ids never collide across chats.
  const midRef = useRef(0)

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

  // Auto-title the chat from its first user message.
  useEffect(() => {
    if (chat && chat.title === 'New chat' && messages.length > 0) {
      const first = messages[0]
      if (first.role === 'user' && first.text) {
        updateChat(chatId, { title: first.text.slice(0, 40) })
      }
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [messages.length])

  // ---- local message helpers (operate on the store) --------------------

  const patchMessage = (id: number, patch: Partial<ChatMessage>) =>
    updateChat(chatId, {
      messages: (chatRef.current?.messages ?? []).map((m) => (m.id === id ? { ...m, ...patch } : m)),
    })

  const nextId = () => ++midRef.current

  // ---- free streaming chat (real server) ---------------------------------

  function sendFreeChat(text: string) {
    setInput('')
    setBusy(true)

    const userId = nextId()
    const assistantId = nextId()
    recordUsage({ chatsSent: store.usage.chatsSent + 1 })
    recordActivity({ action: 'chat.send', target: 'chat', summary: text })

    appendChatMessages(chatId, [
      { id: userId, role: 'user', text, status: 'done' },
      { id: assistantId, role: 'assistant', text: '', status: 'streaming' },
    ])
    // Give React a tick to paint, then start the stream.
    requestScroll()

    let pending = ''
    let raf: number | null = null
    let words = 0
    const flush = () => {
      raf = null
      if (!pending) return
      const chunk = pending
      pending = ''
      patchMessage(assistantId, { text: (getText(assistantId) || '') + chunk })
      requestScroll()
    }

    cancelRef.current = streamChat(text, {
      sessionId: sessionId || undefined,
      onWord(word) {
        if (!word) return
        pending += word
        words += 1
        if (raf == null) raf = requestAnimationFrame(flush)
      },
      onDone(_full, resolvedSessionId) {
        if (raf != null) cancelAnimationFrame(raf)
        raf = null
        const rest = pending
        pending = ''
        patchMessage(assistantId, { text: (getText(assistantId) || '') + rest, status: 'done' })
        if (resolvedSessionId && resolvedSessionId !== sessionId) {
          updateChat(chatId, { sessionId: resolvedSessionId })
        }
        if (words) recordUsage({ wordsReceived: store.usage.wordsReceived + words })
        requestScroll()
        setBusy(false)
        cancelRef.current = null
      },
      onError(err) {
        if (raf != null) cancelAnimationFrame(raf)
        raf = null
        pending = ''
        patchMessage(assistantId, {
          text: (getText(assistantId) ? getText(assistantId) + '\n' : '') + '⚠ ' + err,
          status: 'error',
        })
        setBusy(false)
        cancelRef.current = null
      },
    })
  }

  const getText = (id: number) => chatRef.current?.messages.find((m) => m.id === id)?.text

  // ---- guided integration flow (ask-first, then step-by-step) ------------

  function startBuild(text: string, kind: BuildKind, scenario: string) {
    setInput('')
    setBusy(true)

    const userId = nextId()
    const assistantId = nextId()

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

    recordUsage({ integrationsProposed: store.usage.integrationsProposed + 1 })
    recordActivity({ action: `build.${kind}.propose`, target: selected.id, summary: scenario })

    appendChatMessages(chatId, [
      { id: userId, role: 'user', text, status: 'done' },
      {
        id: assistantId,
        role: 'assistant',
        text: '',
        status: 'done',
        build,
      },
    ])
    requestScroll()
  }

  async function approveBuild(ts: number) {
    const msg = chat?.messages.find((m) => m.id === ts) as (ChatMessage & { build?: BuildState }) | undefined
    const build = msg?.build
    if (!build || build.stage !== 'proposal') return

    const ctrl = { aborted: false }
    ctrlRef.current.set(ts, ctrl)

    recordUsage({ integrationsApproved: store.usage.integrationsApproved + 1 })
    recordActivity({
      action: `build.${build.kind}.approve`,
      target: build.selected.id,
      summary: build.scenario,
    })

    for (const def of PIPELINE) {
      if (ctrl.aborted) break
      patchBuild(ts, { stage: def.stage })
      const [start, end] = STAGE_RANGE[def.stage]
      const stepCount = def.hints.length
      for (let i = 0; i < stepCount; i++) {
        if (ctrl.aborted) break
        const prog = Math.round(start + ((end - start) * (i + 1)) / stepCount)
        patchBuild(ts, { progress: prog })
        addLog(ts, def.stage, 'think', def.hints[i])
        recordUsage({ pipelineSteps: store.usage.pipelineSteps + 1 })
        recordActivity({
          action: `build.${build.kind}.${def.stage}`,
          target: build.selected.id,
          summary: def.hints[i],
        })
        await sleep(520)
      }
    }

    ctrlRef.current.delete(ts)
    if (ctrl.aborted) return

    const t = scenarioTest(build.selected.name, build.kind)
    patchBuild(ts, {
      stage: 'ready',
      progress: 100,
      test: { input: t.input, reply: t.reply, state: 'idle' },
    })
    recordActivity({
      action: `build.${build.kind}.ready`,
      target: build.selected.id,
      summary: build.selected.name,
    })
    if (build.kind === 'agent') {
      recordUsage({
        agentsIntegrated: [
          {
            id: build.selected.id,
            name: build.selected.name,
            role: build.selected.role || '',
            description: build.selected.description || '',
            ts: Date.now(),
          },
          ...store.usage.agentsIntegrated,
        ].slice(0, 50),
      })
    } else {
      recordUsage({
        toolsIntegrated: [
          { id: build.selected.id, name: build.selected.name, category: build.selected.category || '', ts: Date.now() },
          ...store.usage.toolsIntegrated,
        ].slice(0, 50),
      })
    }
    setBusy(false)
    requestScroll()
  }

  function cancelBuild(ts: number) {
    const ctrl = ctrlRef.current.get(ts)
    if (ctrl) ctrl.aborted = true
    const msg = chat?.messages.find((m) => m.id === ts) as (ChatMessage & { build?: BuildState }) | undefined
    const build = msg?.build
    if (!build) return
    ctrlRef.current.delete(ts)
    patchBuild(ts, { stage: 'cancelled' })
    recordUsage({ integrationsCancelled: store.usage.integrationsCancelled + 1 })
    recordActivity({
      action: `build.${build.kind}.cancel`,
      target: build.selected.id,
      summary: build.scenario,
    })
    addLog(ts, 'cancelled', 'warn', cancelMessage(build.kind, build.selected.name))
    setBusy(false)
    requestScroll()
  }

  async function runTest(ts: number) {
    const msg = chat?.messages.find((m) => m.id === ts) as (ChatMessage & { build?: BuildState }) | undefined
    const build = msg?.build
    if (!build || build.test.state !== 'idle') return
    patchBuild(ts, { test: { ...build.test, state: 'running', reply: '' } })
    recordActivity({
      action: `build.${build.kind}.test`,
      target: build.selected.id,
      summary: build.test.input,
    })
    await sleep(900)
    const ctrl = ctrlRef.current.get(ts)
    if (ctrl?.aborted) return
    patchBuild(ts, { test: { ...build.test, state: 'done', reply: build.test.reply } })
    recordUsage({
      scenarioTests: [
        { agent: build.selected.name, input: build.test.input, reply: build.test.reply, ts: Date.now() },
        ...store.usage.scenarioTests,
      ].slice(0, 50),
    })
    requestScroll()
  }

  const patchBuild = (id: number, patch: Partial<BuildState>) => {
    const cur = chatRef.current?.messages.find((m) => m.id === id) as (ChatMessage & { build?: BuildState }) | undefined
    if (!cur?.build) return
    updateChat(chatId, {
      messages: (chatRef.current?.messages ?? []).map((m) =>
        m.id === id ? ({ ...m, build: { ...cur.build, ...patch } } as ChatMessage & { build: BuildState }) : m,
      ),
    })
  }

  const addLog = (ts: number, stage: PipelineStage, kind: LogLine['kind'], text: string) => {
    const cur = chatRef.current?.messages.find((m) => m.id === ts) as (ChatMessage & { build?: BuildState }) | undefined
    if (!cur?.build) return
    const line: LogLine = { id: ++_lid, stage, kind, text, at: Date.now() }
    patchBuild(ts, { stage, log: [...cur.build.log, line].slice(-60) })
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
    <>
      <div className="messages" ref={messagesEl} style={{ padding: '16px 18px' }}>
        {messages.map((m) => {
          const build = (m as ChatMessage & { build?: BuildState }).build
          return build ? (
            <BuildCard
              key={m.id}
              ts={m.id}
              build={build}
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
          )
        })}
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
    </>
  )
}

// ---- build card -----------------------------------------------------------

function BuildCard({
  ts,
  build,
  onApprove,
  onCancel,
  onTest,
}: {
  ts: number
  build: BuildState
  onApprove: (ts: number) => void
  onCancel: (ts: number) => void
  onTest: (ts: number) => void
}) {
  const b = build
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
      return 'pending'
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
            {b.selected.description && <p className="build-desc">{b.selected.description}</p>}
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
              <button className="btn" onClick={() => onApprove(ts)}>
                <IconCheck /> Approve &amp; integrate
              </button>
              <button className="btn danger" onClick={() => onCancel(ts)}>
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
                    {stageState(s) === 'done' ? (
                      <IconCheck />
                    ) : stageState(s) === 'active' ? (
                      <span className="dot-spin" />
                    ) : null}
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
              <button className="btn ghost" onClick={() => onTest(ts)} disabled={b.test.state !== 'idle'}>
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
