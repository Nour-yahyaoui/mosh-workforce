// The workspace's own state, and the two rules it exists to enforce.
//
// The old surface re-rendered the whole transcript on every streamed word. That is where the
// flashing copy button came from: each render rebuilt the button's markup, its "copied" state
// lived in the DOM that was thrown away, and the label flickered between "Copy" and "Copied"
// several times per second while an answer streamed. Two decisions fix that class of bug rather
// than the one instance:
//
// 1. **A message is identified by its id, and a component keyed by it keeps its own DOM.** React
//    reconciles; the button is the same element across renders, so its local state survives.
// 2. **Streaming text never replaces the message object identity** — it is held in a separate map
//    of `id -> text`, so a streaming answer does not clone the whole message list on every word.
//
// Everything here is a plain reducer over an immutable snapshot: no derived state kept in two
// places, which is the other half of why the old surface disagreed with itself.

'use client'

import { useCallback, useMemo, useReducer } from 'react'

import type { ActivityEntry, DeskChat, DeskSnapshot, LocalAgent, SkillFile, UsageStats } from './types'

export interface WorkspaceState {
  ready: boolean
  error: string | null
  chats: DeskChat[]
  activeChatId: string | null
  /** Answer text that is still arriving, by assistant message id. */
  streaming: Record<number, string>
  /** A turn that has been sent but not yet answered, by chat id. */
  waiting: Record<string, boolean>
  skills: SkillFile[]
  agents: LocalAgent[]
  attachedSkillIds: string[]
  activity: ActivityEntry[]
  usage: UsageStats | null
  brainUrl: string
  tokenSet: boolean
  built: string
}

type Action =
  | { type: 'loaded'; snapshot: DeskSnapshot; built: string }
  | { type: 'load-failed'; message: string }
  | { type: 'chat'; chat: DeskChat }
  | { type: 'chats'; chats: DeskChat[] }
  | { type: 'select'; id: string | null }
  | { type: 'stream-start'; chatId: string; messageId: number }
  | { type: 'stream-word'; messageId: number; word: string }
  | { type: 'stream-end'; chatId: string; messageId: number; status: string }
  | { type: 'waiting'; chatId: string; value: boolean }
  | { type: 'attach'; id: string }
  | { type: 'detach'; id: string }
  | { type: 'skills'; skills: SkillFile[] }
  | { type: 'agents'; agents: LocalAgent[] }
  | { type: 'activity'; activity: ActivityEntry[] }

const initial: WorkspaceState = {
  ready: false,
  error: null,
  chats: [],
  activeChatId: null,
  streaming: {},
  waiting: {},
  skills: [],
  agents: [],
  attachedSkillIds: [],
  activity: [],
  usage: null,
  brainUrl: '',
  tokenSet: false,
  built: '',
}

function replaceChat(chats: DeskChat[], chat: DeskChat): DeskChat[] {
  const index = chats.findIndex((c) => c.id === chat.id)
  if (index === -1) return [chat, ...chats]
  const next = chats.slice()
  next[index] = chat
  return next
}

function reducer(state: WorkspaceState, action: Action): WorkspaceState {
  switch (action.type) {
    case 'loaded': {
      const chats = [...action.snapshot.state.chats].sort((a, b) => b.updated_at - a.updated_at)
      const active =
        state.activeChatId && chats.some((c) => c.id === state.activeChatId)
          ? state.activeChatId
          : chats[0]?.id ?? null
      return {
        ...state,
        ready: true,
        error: null,
        chats,
        activeChatId: active,
        skills: action.snapshot.skills,
        agents: action.snapshot.local_agents,
        activity: [...action.snapshot.state.activity].reverse(),
        usage: action.snapshot.state.usage,
        brainUrl: action.snapshot.state.brain_url,
        tokenSet: Boolean(action.snapshot.state.token_set),
        built: action.built,
      }
    }
    case 'load-failed':
      return { ...state, ready: true, error: action.message }
    case 'chat':
      return { ...state, chats: replaceChat(state.chats, action.chat) }
    case 'chats': {
      // Drop a streamed answer only once the refetched transcript actually carries it.
      //
      // The first version of this cleared the streamed text on `stream-end`, before the refetch
      // landed — so a finished answer vanished for a frame, and stayed vanished if the refetch
      // failed. Comparing lengths is enough: the stored copy is the same text plus whatever the
      // desk appended (a warning line), never less.
      const streaming = { ...state.streaming }
      const waiting = { ...state.waiting }
      const incoming = new Map<number, string>()
      const done = new Set<string>()
      for (const chat of action.chats) {
        for (const message of chat.messages) {
          incoming.set(message.id, message.text)
          if (message.status === 'done' || message.status === 'error') done.add(chat.id)
        }
      }
      for (const id of Object.keys(streaming)) {
        const stored = incoming.get(Number(id))
        if (stored !== undefined && stored.trim().length >= streaming[Number(id)].trim().length) {
          delete streaming[Number(id)]
        }
      }
      for (const id of done) delete waiting[id]
      return { ...state, chats: action.chats, streaming, waiting }
    }
    case 'select':
      return { ...state, activeChatId: action.id }
    case 'stream-start':
      return {
        ...state,
        streaming: { ...state.streaming, [action.messageId]: '' },
        waiting: { ...state.waiting, [action.chatId]: true },
      }
    case 'stream-word':
      return {
        ...state,
        streaming: {
          ...state.streaming,
          [action.messageId]: (state.streaming[action.messageId] ?? '') + action.word,
        },
      }
    case 'stream-end': {
      // The text is *not* dropped here. The refetch that follows carries it, and the `chats` case
      // above is what retires it — dropping it first blanked a finished answer for a frame, which
      // is the "it disappears and comes back" the old surface was also criticised for.
      const waiting = { ...state.waiting }
      delete waiting[action.chatId]
      return { ...state, waiting }
    }
    case 'waiting':
      return { ...state, waiting: { ...state.waiting, [action.chatId]: action.value } }
    case 'attach':
      return state.attachedSkillIds.includes(action.id)
        ? state
        : { ...state, attachedSkillIds: [...state.attachedSkillIds, action.id] }
    case 'detach':
      return {
        ...state,
        attachedSkillIds: state.attachedSkillIds.filter((id) => id !== action.id),
      }
    case 'skills':
      return { ...state, skills: action.skills }
    case 'agents':
      return { ...state, agents: action.agents }
    case 'activity':
      return { ...state, activity: action.activity }
    default:
      return state
  }
}

export function useWorkspace() {
  const [state, dispatch] = useReducer(reducer, initial)

  const active = useMemo(
    () => state.chats.find((c) => c.id === state.activeChatId) ?? null,
    [state.chats, state.activeChatId],
  )

  const attached = useMemo(
    () => state.skills.filter((s) => state.attachedSkillIds.includes(s.id)),
    [state.skills, state.attachedSkillIds],
  )

  return {
    state,
    active,
    attached,
    dispatch: useCallback((action: Action) => dispatch(action), []),
  }
}

export type Dispatch = (action: Action) => void
