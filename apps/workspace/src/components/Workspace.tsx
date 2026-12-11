'use client'

import { useCallback, useEffect, useRef, useState } from 'react'

import { api, SignedOut, streamAnswer } from '@/lib/api'
import { useWorkspace } from '@/lib/store'
import type { BuildInfo, Mode, WorkspaceTree } from '@/lib/types'

import { Composer } from './Composer'
import { Message } from './Message'
import { Preview, resolveKey, type PreviewTarget } from './Preview'
import { Rail } from './Rail'
import { Settings } from './Settings'
import { IconPanel, IconRefresh, IconSpark } from './icons'

/**
 * The workspace.
 *
 * One screen: conversations on the left, the transcript in the middle, the preview on the right
 * when there is something to look at. The old surface had seven tabs across the top and the
 * preview was a panel inside one of them, which is why nobody found it.
 *
 * The flows worth reading:
 *
 * - `send` — the desk decides whether a turn is `chat` (stream it) or `orchestrate` (show the run).
 *   Both reload the transcript afterwards, because the desk is the record and this app is a view of
 *   it: reconciling two sources of truth is where the old surface's states drifted apart.
 * - `openArtifact` — a name is resolved to a stored key through the desk's tree, then the panel is
 *   given that key. Opening no longer depends on the file being reachable by a guessed path.
 */
export function Workspace({ initial }: { initial: WorkspaceTree | null }) {
  const { state, active, attached, dispatch } = useWorkspace()
  const [mode, setMode] = useState<Mode>('build')
  const [railCollapsed, setRailCollapsed] = useState(false)
  const [settingsOpen, setSettingsOpen] = useState(false)
  const [target, setTarget] = useState<PreviewTarget | null>(null)
  const [tree, setTree] = useState<WorkspaceTree | null>(initial)
  const [notice, setNotice] = useState<string | null>(null)
  const stopStream = useRef<(() => void) | null>(null)
  const bottom = useRef<HTMLDivElement>(null)

  const refreshTree = useCallback(() => {
    void api
      .tree()
      .then(setTree)
      .catch(() => {
        /* The tree is an index, not the truth: a failed listing must not blank the panel. */
      })
  }, [])

  const load = useCallback(async () => {
    try {
      const [snapshot, build] = await Promise.all([
        api.snapshot(),
        // A desk that answers `/build` with an error is not a reason to fail the whole load: the
        // build string is a label in the rail footer.
        api.build().catch((): BuildInfo => ({})),
      ])
      dispatch({
        type: 'loaded',
        snapshot,
        built: [build.version_name ?? build.version, build.commit?.slice(0, 7)]
          .filter(Boolean)
          .join(' · '),
      })
    } catch (error) {
      // `SignedOut` is the desk answering, not the desk being absent. The distinction is the
      // whole of the reported bug: a 401 was shown as "cannot reach the desk".
      dispatch({
        type: 'load-failed',
        message:
          error instanceof Error ? error.message : 'The desk could not be reached.',
        kind: error instanceof SignedOut ? 'signin' : 'offline',
      })
    }
  }, [dispatch])

  useEffect(() => {
    void load()
    refreshTree()
  }, [load, refreshTree])

  // Keep the newest turn in view while an answer streams, but never yank a person who has scrolled
  // up to read: the check is "were we already near the bottom", not "did the content change".
  //
  // `document` is the wrong scroller here. The transcript is the element that scrolls, so
  // `documentElement.scrollHeight - window.scrollY` is a number about a page that never moves —
  // it reads as "always near the bottom", and the follow would pull the view down while someone
  // was reading an earlier turn.
  useEffect(() => {
    const node = bottom.current
    const scroller = node?.closest('.transcript')
    if (!node || !scroller) return
    const distance = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight
    if (distance < 320) node.scrollIntoView({ block: 'end' })
  }, [active?.messages.length, Object.keys(state.streaming).length])

  const reloadChat = useCallback(async () => {
    try {
      const snapshot = await api.snapshot()
      const fresh = snapshot.state.chats
      dispatch({ type: 'chats', chats: [...fresh].sort((a, b) => b.updated_at - a.updated_at) })
      dispatch({ type: 'skills', skills: snapshot.skills })
      dispatch({ type: 'agents', agents: snapshot.local_agents })
    } catch {
      /* Leave the transcript as it is; the streamed text is still on screen. */
    }
  }, [dispatch])

  const send = useCallback(
    async (text: string) => {
      setNotice(null)
      let chatId = state.activeChatId
      try {
        if (!chatId) {
          const created = await api.createChat()
          dispatch({ type: 'chat', chat: created })
          dispatch({ type: 'select', id: created.id })
          chatId = created.id
        }
        dispatch({ type: 'waiting', chatId: chatId!, value: true })
        const skillIds = attached.map((s) => s.id)
        const result = await api.send(chatId, text, skillIds, mode)
        if (result.chat) dispatch({ type: 'chat', chat: result.chat })

        if (result.mode === 'orchestrate') {
          dispatch({ type: 'waiting', chatId: chatId!, value: false })
          refreshTree()
          return
        }

        if (result.mode === 'chat' && result.assistant_msg_id) {
          const messageId = result.assistant_msg_id
          dispatch({ type: 'stream-start', chatId: chatId!, messageId })
          stopStream.current = streamAnswer(chatId!, messageId, text, skillIds, mode, {
            onWord: (word) => dispatch({ type: 'stream-word', messageId, word }),
            onDone: () => {
              dispatch({ type: 'stream-end', chatId: chatId!, messageId, status: 'done' })
              void reloadChat()
              refreshTree()
            },
            onError: (message) => {
              dispatch({ type: 'stream-end', chatId: chatId!, messageId, status: 'error' })
              setNotice(message)
              void reloadChat()
            },
          })
        }
      } catch (error) {
        dispatch({ type: 'waiting', chatId: chatId ?? '', value: false })
        setNotice(error instanceof Error ? error.message : 'The message could not be sent.')
      }
    },
    [attached, dispatch, mode, refreshTree, reloadChat, state.activeChatId],
  )

  const runTurn = useCallback(
    async (runId: string, action: 'execute' | 'cancel') => {
      setNotice(null)
      try {
        await (action === 'execute' ? api.executeRun(runId) : api.cancelRun(runId))
      } catch (error) {
        setNotice(error instanceof Error ? error.message : 'That run could not be started.')
      }
      await reloadChat()
      refreshTree()
    },
    [reloadChat, refreshTree],
  )

  /**
   * Open a produced file.
   *
   * A target may already carry a key (the Files tab knows it) or only a name (an artifact in a run
   * does). A name is resolved against the desk's tree, and the tree is re-read first if the file is
   * new — otherwise a page written ten seconds ago would look missing.
   */
  const openArtifact = useCallback(
    async (jobs: PreviewTarget[]) => {
      const job = jobs[0]
      if (!job) return
      if (!job.key.startsWith('name:')) {
        setTarget(job)
        return
      }
      const name = job.key.slice('name:'.length)
      const chatId = state.activeChatId
      if (!chatId) return
      let key = resolveKey(tree, chatId, name)
      if (!key) {
        try {
          const fresh = await api.tree()
          setTree(fresh)
          key = resolveKey(fresh, chatId, name)
        } catch {
          key = null
        }
      }
      if (!key) {
        setNotice(`“${name}” is not in the desk's file list yet. Refresh the files and try again.`)
        return
      }
      setTarget({ key, name })
    },
    [state.activeChatId, tree],
  )

  const newChat = useCallback(async () => {
    try {
      const created = await api.createChat()
      dispatch({ type: 'chat', chat: created })
      dispatch({ type: 'select', id: created.id })
    } catch (error) {
      setNotice(error instanceof Error ? error.message : 'A conversation could not be started.')
    }
  }, [dispatch])

  // ⌘K / Ctrl-K starts a conversation, the one shortcut worth teaching.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault()
        void newChat()
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [newChat])

  const waiting = state.activeChatId ? Boolean(state.waiting[state.activeChatId]) : false
  const streamingAny = Object.keys(state.streaming).length > 0

  return (
    <div
      className="shell"
      data-preview-open={target ? 'true' : undefined}
      /* The grid track has to shrink, not just the contents. Without this the collapsed rail was
         264px of empty background with a small icon centred in it. */
      data-collapsed={railCollapsed ? 'true' : undefined}
    >
      <Rail
        chats={state.chats}
        activeId={state.activeChatId}
        onSelect={(id) => {
          dispatch({ type: 'select', id })
          setTarget(null)
        }}
        onNew={() => void newChat()}
        onDelete={(id) => {
          void api.deleteChat(id).then(() => load())
        }}
        onSettings={() => setSettingsOpen(true)}
        built={state.built}
        collapsed={railCollapsed}
        onToggle={() => setRailCollapsed((v) => !v)}
      />

      <main className="main">
        <header className="main-head">
          <div className="main-title">
            {railCollapsed && (
              /* Only where the collapsed rail is not on screen. Above 860px the rail keeps its own
                 toggle button, and two of them, 3px apart and both draw the same glyph, read as a
                 rendering fault rather than as one action offered twice. Below 860px the collapsed
                 rail is `display: none`, so this is the only way back — which is why it stays. */
              <button
                type="button"
                className="icon-button main-rail-toggle"
                onClick={() => setRailCollapsed(false)}
                title="Show conversations"
              >
                <IconPanel size={16} />
              </button>
            )}
            <h1>{active?.title || 'New conversation'}</h1>
            <span className="main-sub">
              {mode === 'build' ? 'Build — the workforce writes files' : 'Plan — a decision, not a document'}
            </span>
          </div>
          <div className="main-tools">
            <button type="button" className="icon-button" onClick={() => void load()} title="Reload from the desk">
              <IconRefresh size={16} />
            </button>
            {target && (
              <span className="main-tool-note">preview open</span>
            )}
          </div>
        </header>

        {/* Three different problems, three different sentences. The desk is one of the few things
            here that can fail for reasons only the person in front of it can fix, so the banner
            says which one it is and offers the action that helps — a process to start, or a
            button to press. */}
        {state.errorKind === 'signin' && (
          <div className="banner is-signin" role="alert">
            <strong>Sign in to your workspace.</strong> This desk keeps each account's
            conversations and files apart, so it needs to know who you are.
            <a className="banner-action" href="/signin/start">
              Continue with GitHub
            </a>
          </div>
        )}
        {state.error && state.errorKind !== 'signin' && (
          <div className="banner is-bad" role="alert">
            <strong>
              {state.errorKind === 'offline' ? 'The desk is not running.' : 'The desk refused.'}
            </strong>{' '}
            {state.error}
            <button type="button" className="banner-action" onClick={() => void load()}>
              Try again
            </button>
          </div>
        )}
        {notice && (
          <div className="banner" role="status">
            {notice}
            <button type="button" className="banner-action" onClick={() => setNotice(null)}>
              Dismiss
            </button>
          </div>
        )}

        <div className="transcript">
          {state.ready && !state.error && !active?.messages.length && (
            <div className="welcome">
              <img src="/logo.png" alt="" width={64} height={64} className="welcome-mark" />
              <h2>What are we making?</h2>
              <p>
                Describe a page, a tool or a change. Mosh plans it, hands it to the workforce, and
                writes the files where you can open them.
              </p>
              <div className="starters">
                {[
                  'A landing page for an olive oil press in Sfax',
                  'A pricing page with three tiers and a comparison table',
                  'A one-page dashboard for a delivery business',
                ].map((starter) => (
                  <button
                    key={starter}
                    type="button"
                    className="starter"
                    onClick={() => void send(starter)}
                  >
                    <IconSpark size={14} />
                    <span>{starter}</span>
                  </button>
                ))}
              </div>
            </div>
          )}

          {active?.messages.map((message) => (
            <Message
              key={message.id}
              message={message}
              streamingText={state.streaming[message.id]}
              onOpenFile={(job) => void openArtifact([job])}
              onExecuteRun={(id) => void runTurn(id, 'execute')}
              onCancelRun={(id) => void runTurn(id, 'cancel')}
              onArtifacts={(names) => void openArtifact(names.map((n) => ({ key: `name:${n}`, name: n })))}
            />
          ))}
          {/* Signed out: the transcript is empty because there is nothing to show yet, not because
              nothing has been made. A welcome with the way in is the honest version of an empty
              room — and the composer is hidden below, so the page cannot offer a box that refuses
              every message. */}
          {state.signedOut && (
            <div className="welcome">
              <img src="/logo.png" alt="" width={44} height={44} className="welcome-mark" />
              <h2>Your workforce, in your workspace.</h2>
              <p>
                Sign in with GitHub and Mosh keeps your conversations, memory and the files it
                writes in a workspace only you can open. No password, no separate registration.
              </p>
              <a className="welcome-cta" href="/signin/start">
                Continue with GitHub
              </a>
              <p className="welcome-foot">
                First sign-in creates your account. The desk never sees your GitHub password.
              </p>
            </div>
          )}
          <div ref={bottom} />
        </div>

        {!state.signedOut && (
        <Composer
          disabled={!state.ready || Boolean(state.error)}
          busy={waiting || streamingAny}
          mode={mode}
          onMode={setMode}
          skills={state.skills}
          attached={attached}
          onAttach={(id) => dispatch({ type: 'attach', id })}
          onDetach={(id) => dispatch({ type: 'detach', id })}
          onSend={(text) => void send(text)}
          onStop={() => {
            stopStream.current?.()
            stopStream.current = null
          }}
        />
        )}
      </main>

      <Preview target={target} onClose={() => setTarget(null)} />

      {settingsOpen && (
        <Settings
          onClose={() => setSettingsOpen(false)}
          skills={state.skills}
          agents={state.agents}
          usage={state.usage}
          brainUrl={state.brainUrl}
          tokenSet={state.tokenSet}
          tree={tree}
          chats={state.chats}
          account={state.account}
          onRefresh={() => {
            void load()
            refreshTree()
          }}
        />
      )}
    </div>
  )
}
