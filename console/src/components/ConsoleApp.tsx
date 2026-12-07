'use client'

import { useCallback, useEffect, useRef, useState } from 'react'
import { api } from '@/lib/api'
import {
  loadStore,
  saveConfig,
  setServerStatus,
  useStore,
} from '@/lib/store'

import ChatView from './views/ChatView'
import AgentsView from './views/AgentsView'
import ToolsView from './views/ToolsView'
import FilesView from './views/FilesView'
import ActivityView from './views/ActivityView'
import UsageView from './views/UsageView'
import SettingsView from './views/SettingsView'
import {
  IconActivity,
  IconBrain,
  IconBrainLarge,
  IconChat,
  IconChart,
  IconFile,
  IconRefresh,
  IconSettings,
  IconUsers,
  IconWrench,
} from './icons'

export type TabId = 'chat' | 'agents' | 'tools' | 'files' | 'activity' | 'usage' | 'settings'

const TABS: Array<{ id: TabId; label: string; Icon: () => React.ReactElement }> = [
  { id: 'chat', label: 'Chat', Icon: IconChat },
  { id: 'agents', label: 'Agents', Icon: IconUsers },
  { id: 'tools', label: 'Tools', Icon: IconWrench },
  { id: 'files', label: 'Files', Icon: IconFile },
  { id: 'activity', label: 'Activity', Icon: IconActivity },
  { id: 'usage', label: 'Usage', Icon: IconChart },
  { id: 'settings', label: 'Settings', Icon: IconSettings },
]

// Primary destinations shown in the mobile bottom navigation bar.
const BOTTOM_TABS = TABS.filter((t) =>
  ['chat', 'agents', 'tools', 'files', 'activity'].includes(t.id),
)

const POLL_MS = 30_000

export default function ConsoleApp() {
  const store = useStore()
  // Avoid hydration mismatch: localStorage is only available in the browser.
  const [mounted, setMounted] = useState(false)
  const [active, setActive] = useState<TabId>('chat')
  const [checking, setChecking] = useState(false)
  const checkSeq = useRef(0)

  const checkStatus = useCallback(async () => {
    const seq = ++checkSeq.current
    setChecking(true)
    try {
      const s = await api.health()
      if (seq !== checkSeq.current) return
      setServerStatus({ ok: true, health: s, at: Date.now() })
    } catch (e) {
      if (seq !== checkSeq.current) return
      setServerStatus({ ok: false, error: e instanceof Error ? e.message : String(e), at: Date.now() })
    } finally {
      setChecking(false)
    }
  }, [])

  // Hydrate from localStorage and do the first connection check on mount.
  useEffect(() => {
    loadStore()
    setMounted(true)
  }, [])

  // Poll the health endpoint, and restart polling (with an immediate check)
  // whenever the configured server URL changes.
  const serverUrl = store.serverUrl
  useEffect(() => {
    if (!mounted) return
    checkStatus()
    const t = setInterval(checkStatus, POLL_MS)
    return () => clearInterval(t)
  }, [mounted, serverUrl, checkStatus])

  const onSettingsChanged = useCallback(() => {
    saveConfig()
    checkStatus()
  }, [checkStatus])

  const online = store.serverStatus ? store.serverStatus.ok : null
  const statusLabel = checking
    ? 'checking…'
    : online === true
      ? 'connected'
      : online === false
        ? 'offline'
        : 'not checked'

  if (!mounted) {
    // Pre-hydration gate: same shell shape, no server-dependent data.
    return (
      <div className="app">
        <aside className="sidebar">
          <div className="brand">
            <div className="logo">
              <IconBrainLarge />
            </div>
            <div>
              <h1>MOSH</h1>
              <small>CONSOLE</small>
            </div>
          </div>
        </aside>
        <main className="main" />
      </div>
    )
  }

  return (
    <div className="app">
      <aside className="sidebar">
        <div className="brand">
          <div className="logo">
            <IconBrain />
          </div>
          <div>
            <h1>MOSH</h1>
            <small>CONSOLE</small>
          </div>
        </div>
        <div className="tagline">
          Local control interface for the Mosh server. Chat, or ask Mosh to build an agent or tool —
          Mosh always asks first, then walks you through every step.
        </div>

        <nav className="nav">
          {TABS.map((t) => (
            <button
              key={t.id}
              type="button"
              className={`nav-item${active === t.id ? ' active' : ''}`}
              onClick={() => setActive(t.id)}
            >
              <t.Icon />
              <span>{t.label}</span>
            </button>
          ))}
        </nav>

        <div className="foot">
          {store.serverUrl}
          <br />
          user: {store.user || 'local'}
        </div>
      </aside>

      <main className="main">
        <div className="topbar">
          <h2>{TABS.find((t) => t.id === active)?.label}</h2>
          <div className="spacer" />
          <span className={`pill${online === true ? ' online' : online === false ? ' offline' : ''}`}>
            <span className="dot" />
            {statusLabel}
          </span>
          <button className="btn ghost" onClick={checkStatus} disabled={checking}>
            <IconRefresh /> Check
          </button>
        </div>

        {active === 'chat' && <ChatView />}
        {active === 'agents' && <AgentsView />}
        {active === 'tools' && <ToolsView />}
        {active === 'files' && <FilesView />}
        {active === 'activity' && <ActivityView />}
        {active === 'usage' && <UsageView />}
        {active === 'settings' && <SettingsView onChanged={onSettingsChanged} />}
      </main>

      <nav className="bottom-nav" aria-label="Primary">
        {BOTTOM_TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            className={`bottom-nav-item${active === t.id ? ' active' : ''}`}
            onClick={() => setActive(t.id)}
          >
            <t.Icon />
            <span>{t.label}</span>
          </button>
        ))}
      </nav>
    </div>
  )
}
