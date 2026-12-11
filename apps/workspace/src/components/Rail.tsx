'use client'

import { useMemo, useState } from 'react'

import type { DeskChat } from '@/lib/types'

import { IconGear, IconPanel, IconPlus, IconSearch } from './icons'

interface Props {
  chats: DeskChat[]
  activeId: string | null
  onSelect: (id: string) => void
  onNew: () => void
  onDelete: (id: string) => void
  onSettings: () => void
  built: string
  collapsed: boolean
  onToggle: () => void
}

/** Grouped by when it was last touched, which is how a person looks for a conversation. */
function bucket(ts: number): string {
  const day = 86_400_000
  const age = Date.now() - ts
  if (age < day) return 'Today'
  if (age < 2 * day) return 'Yesterday'
  if (age < 7 * day) return 'This week'
  if (age < 30 * day) return 'This month'
  return 'Earlier'
}

export function Rail({
  chats,
  activeId,
  onSelect,
  onNew,
  onDelete,
  onSettings,
  built,
  collapsed,
  onToggle,
}: Props) {
  const [query, setQuery] = useState('')

  const groups = useMemo(() => {
    const needle = query.trim().toLowerCase()
    const hits = needle
      ? chats.filter(
          (chat) =>
            chat.title.toLowerCase().includes(needle) ||
            chat.messages.some((m) => m.text.toLowerCase().includes(needle)),
        )
      : chats
    const out = new Map<string, DeskChat[]>()
    for (const chat of hits) {
      const key = bucket(chat.updated_at)
      const list = out.get(key) ?? []
      list.push(chat)
      out.set(key, list)
    }
    return [...out.entries()]
  }, [chats, query])

  if (collapsed) {
    return (
      <nav className="rail rail-collapsed" aria-label="Conversations">
        <button type="button" className="icon-button" onClick={onToggle} title="Show conversations">
          <IconPanel size={16} />
        </button>
        <button type="button" className="icon-button" onClick={onNew} title="New conversation">
          <IconPlus size={16} />
        </button>
      </nav>
    )
  }

  return (
    <nav className="rail" aria-label="Conversations">
      <div className="rail-brand">
        {/* The logo is the one thing carried over unchanged: a hand-inked mask with gold leaf. */}
        <img src="/logo.png" alt="" width={30} height={30} className="rail-mark" />
        <div className="rail-wordmark">
          <span className="wordmark">Mosh</span>
          <span className="rail-tag">workforce</span>
        </div>
        <button type="button" className="icon-button" onClick={onToggle} title="Hide conversations">
          <IconPanel size={16} />
        </button>
      </div>

      <button type="button" className="new-chat" onClick={onNew}>
        <IconPlus size={15} />
        <span>New conversation</span>
        <kbd>⌘K</kbd>
      </button>

      <label className="search">
        <IconSearch size={14} />
        <input
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          placeholder="Search conversations"
          aria-label="Search conversations"
        />
      </label>

      <div className="rail-scroll">
        {groups.length === 0 && (
          <p className="rail-empty">
            {query ? 'Nothing matches that.' : 'No conversations yet. Write one below to begin.'}
          </p>
        )}
        {groups.map(([label, items]) => (
          <section className="rail-group" key={label}>
            <h2 className="rail-group-title">{label}</h2>
            <ul>
              {items.map((chat) => (
                <li key={chat.id}>
                  <div className="rail-row" data-active={chat.id === activeId || undefined}>
                    <button
                      type="button"
                      className="rail-item"
                      onClick={() => onSelect(chat.id)}
                      title={chat.title}
                    >
                      <span className="rail-item-title">
                        {chat.title || 'Untitled conversation'}
                      </span>
                      <span className="rail-item-meta">
                        {chat.messages.length} message{chat.messages.length === 1 ? '' : 's'}
                      </span>
                    </button>
                    <button
                      type="button"
                      className="rail-delete"
                      onClick={() => onDelete(chat.id)}
                      title={`Delete "${chat.title || 'Untitled conversation'}"`}
                      aria-label={`Delete ${chat.title || 'conversation'}`}
                    >
                      ×
                    </button>
                  </div>
                </li>
              ))}
            </ul>
          </section>
        ))}
      </div>

      <footer className="rail-foot">
        <button type="button" className="rail-foot-button" onClick={onSettings}>
          <IconGear size={15} />
          Settings
        </button>
        <span className="rail-build" title="The desk build this workspace is talking to">
          {built || 'desk'}
        </span>
      </footer>
    </nav>
  )
}
