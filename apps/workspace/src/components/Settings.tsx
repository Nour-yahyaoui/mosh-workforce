'use client'

import { useState } from 'react'

import { api } from '@/lib/api'
import type { DeskChat, LocalAgent, SkillFile, UsageStats, WorkspaceTree } from '@/lib/types'

import { IconClose, IconRefresh } from './icons'

interface Props {
  onClose: () => void
  skills: SkillFile[]
  agents: LocalAgent[]
  usage: UsageStats | null
  brainUrl: string
  tokenSet: boolean
  tree: WorkspaceTree | null
  chats: DeskChat[]
  /** The signed-in account's login, or `null` when the desk has no accounts. */
  account: string | null
  onRefresh: () => void
}

type Tab = 'brain' | 'skills' | 'agents' | 'files' | 'usage'

const TABS: { id: Tab; label: string }[] = [
  { id: 'brain', label: 'Brain' },
  { id: 'skills', label: 'Skills' },
  { id: 'agents', label: 'Agents' },
  { id: 'files', label: 'Files' },
  { id: 'usage', label: 'Usage' },
]

/**
 * Everything that is not a conversation.
 *
 * Five tabs rather than five views: settings are a place a person visits and leaves, not a place
 * they live. The old surface had Settings, Files, Activity and Usage as top-level destinations,
 * which is four rooms to keep tidy beside the one room the work happens in.
 */
export function Settings({ onClose, skills, agents, usage, brainUrl, tokenSet, tree, chats, account, onRefresh }: Props) {
  const [tab, setTab] = useState<Tab>('brain')
  const [busy, setBusy] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)
  const [name, setName] = useState('')
  const [content, setContent] = useState('')

  const titleOf = (id: string) => chats.find((chat) => chat.id === id)?.title || id

  async function run(label: string, action: () => Promise<unknown>, after = 'Done.') {
    setBusy(label)
    setNotice(null)
    try {
      await action()
      setNotice(after)
      onRefresh()
    } catch (error) {
      setNotice(error instanceof Error ? error.message : 'That did not work.')
    } finally {
      setBusy(null)
    }
  }

  return (
    <div className="sheet-backdrop" role="presentation" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className="sheet" role="dialog" aria-modal="true" aria-label="Settings">
        <header className="sheet-head">
          <h1>Settings</h1>
          <button type="button" className="icon-button" onClick={onClose} title="Close (Esc)">
            <IconClose size={16} />
          </button>
        </header>

        <div className="sheet-tabs" role="tablist" aria-label="Settings sections">
          {TABS.map((entry) => (
            <button
              key={entry.id}
              role="tab"
              aria-selected={tab === entry.id}
              className="sheet-tab"
              onClick={() => setTab(entry.id)}
            >
              {entry.label}
            </button>
          ))}
        </div>

        <div className="sheet-body">
          {notice && <p className="sheet-notice">{notice}</p>}

          {tab === 'brain' && (
            <section className="stack">
              <h2>The brain</h2>
              <p className="muted">
                Mosh Desk talks to a brain server that holds the provider keys. The address comes
                from the desk's own configuration (or <code>MOSH_BRAIN_URL</code>), and the token —
                if one is set — never leaves the server.
              </p>
              <dl className="facts">
                <div>
                  <dt>Brain</dt>
                  <dd>
                    <code>{brainUrl || 'not configured'}</code>
                  </dd>
                </div>
                <div>
                  <dt>Bridge token</dt>
                  <dd>{tokenSet ? 'set on the server' : 'not set'}</dd>
                </div>
              </dl>
              <button
                type="button"
                className="ghost-button"
                disabled={busy !== null}
                onClick={() =>
                  run('health', async () => {
                    const health = await api.brainHealth()
                    if (!health.ok) throw new Error(health.error ?? 'The brain did not answer.')
                  }, 'The brain answered.')
                }
              >
                <IconRefresh size={15} />
                <span>Check the brain</span>
              </button>
              <p className="muted small">
                Tiers are chosen per request: build work and every workforce agent that writes
                something run on the heavy coding provider; plans, chat and reviews run on the
                cheap one. Set the keys on the brain, not here.
              </p>
              {/* Only shown when there is a session to end. A desk running with auth disabled has
                  no account at all, and a Sign out button there would reset nothing. */}
              {account !== null && (
                <div className="danger-row">
                  <div>
                    <strong>Signed in{account ? ` as ${account}` : ''}.</strong>
                    <p className="muted small">
                      Signing out ends this browser&apos;s session. Your conversations and files
                      stay in your workspace.
                    </p>
                  </div>
                  <button
                    type="button"
                    className="ghost-button"
                    disabled={busy !== null}
                    onClick={() => {
                      setBusy('signout')
                      // A full navigation, not a fetch: the session lives in a cookie the server
                      // has to clear, and the simplest way to be sure the page is not holding a
                      // stale transcript is to load it again.
                      window.location.href = '/signin/leave'
                    }}
                  >
                    Sign out
                  </button>
                </div>
              )}
            </section>
          )}

          {tab === 'skills' && (
            <section className="stack">
              <h2>Skills</h2>
              <p className="muted">
                A skill is text Mosh is given before it answers — a house style, a stack, a
                checklist. Attach one to a turn in the composer.
              </p>
              <form
                className="skill-form"
                onSubmit={(event) => {
                  event.preventDefault()
                  if (!name.trim() || !content.trim()) return
                  void run('upload', () => api.uploadSkill(name.trim(), content), 'Skill uploaded.').then(() => {
                    setName('')
                    setContent('')
                  })
                }}
              >
                <input
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="Name (e.g. house-style.md)"
                  aria-label="Skill name"
                />
                <textarea
                  value={content}
                  onChange={(e) => setContent(e.target.value)}
                  placeholder="Paste the skill text"
                  rows={5}
                  aria-label="Skill content"
                />
                <button type="submit" className="primary-button" disabled={busy !== null || !name.trim() || !content.trim()}>
                  {busy === 'upload' ? 'Uploading…' : 'Upload skill'}
                </button>
              </form>
              <ul className="rows">
                {skills.length === 0 && <li className="row-empty">No skills yet.</li>}
                {skills.map((skill) => (
                  <li className="row" key={skill.id}>
                    <span className="row-name">{skill.name}</span>
                    <span className="row-meta">{Math.max(1, Math.round(skill.size / 1024))} KB</span>
                    <button
                      type="button"
                      className="row-action"
                      onClick={() => run(`del-${skill.id}`, () => api.deleteSkill(skill.id), 'Skill removed.')}
                      disabled={busy !== null}
                    >
                      Remove
                    </button>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {tab === 'agents' && (
            <section className="stack">
              <h2>Agents</h2>
              <p className="muted">
                The workforce roster. An agent with a local manifest runs through this desk's
                gateway; the rest run on the brain.
              </p>
              <ul className="rows">
                {agents.length === 0 && <li className="row-empty">No local agents installed.</li>}
                {agents.map((agent) => (
                  <li className="row" key={agent.manifest.id}>
                    <span className="row-name">{agent.manifest.name}</span>
                    <span className="row-meta">{agent.installed ? 'installed' : 'roster only'}</span>
                    <button
                      type="button"
                      className="row-action"
                      disabled={busy !== null}
                      onClick={() =>
                        run(
                          agent.manifest.id,
                          () =>
                            agent.installed
                              ? api.uninstallAgent(agent.manifest.id)
                              : api.installAgent(agent.manifest.id),
                          agent.installed ? 'Agent uninstalled.' : 'Agent installed.',
                        )
                      }
                    >
                      {agent.installed ? 'Uninstall' : 'Install'}
                    </button>
                  </li>
                ))}
              </ul>
            </section>
          )}

          {tab === 'files' && (
            <section className="stack">
              <h2>Files</h2>
              <p className="muted">
                Everything the workforce has written, by conversation. Open one from the transcript to
                preview it.
              </p>
              {!tree || tree.chats.length === 0 ? (
                <p className="row-empty">Nothing written yet.</p>
              ) : (
                tree.chats.map((chat) => (
                  <div className="file-group" key={chat.name}>
                    {/* Storage ids are `chat-1`, `answer-1`; a person reading their own files needs
                        their conversation's name. The tree is keyed by id, so the title comes from
                        the chats already on screen, and the id is the fallback for a conversation
                        deleted from the rail but not from disk. */}
                    <h3>{titleOf(chat.name)}</h3>
                    {chat.projects.map((project) => (
                      <div key={project.name}>
                        <p className="file-project">
                          {/^answer-(\d+)$/.test(project.name) ? `Run ${project.name.slice(7)}` : project.name}
                        </p>
                        <ul className="rows">
                          {project.files.map((file) => (
                            <li className="row" key={file.key}>
                              <span className="row-name">{file.name}</span>
                              <span className="row-meta">{Math.max(1, Math.round(file.size / 1024))} KB</span>
                            </li>
                          ))}
                        </ul>
                      </div>
                    ))}
                  </div>
                ))
              )}
            </section>
          )}

          {tab === 'usage' && (
            <section className="stack">
              <h2>Usage</h2>
              {!usage ? (
                <p className="row-empty">Nothing measured yet.</p>
              ) : (
                <>
                  <dl className="facts">
                    <div>
                      <dt>Conversations</dt>
                      <dd>{usage.chats_sent}</dd>
                    </div>
                    <div>
                      <dt>Words from Mosh</dt>
                      <dd>{usage.words_received.toLocaleString()}</dd>
                    </div>
                    <div>
                      <dt>Pipeline steps</dt>
                      <dd>{usage.pipeline_steps}</dd>
                    </div>
                    <div>
                      <dt>Agent calls</dt>
                      <dd>{usage.gateway_calls}</dd>
                    </div>
                    <div>
                      <dt>Skills uploaded</dt>
                      <dd>{usage.skills_uploaded}</dd>
                    </div>
                    <div>
                      <dt>Session started</dt>
                      <dd>{new Date(usage.session_start).toLocaleString()}</dd>
                    </div>
                  </dl>
                  <button
                    type="button"
                    className="ghost-button"
                    disabled={busy !== null}
                    onClick={() => run('reset', () => api.resetUsage(), 'Usage reset.')}
                  >
                    Reset counters
                  </button>
                </>
              )}
            </section>
          )}
        </div>
      </div>
    </div>
  )
}
