'use client'

import { memo } from 'react'

import type { ChatMessage } from '@/lib/types'

import { CopyButton } from './CopyButton'
import { Markdown } from './Markdown'
import { RunCard } from './RunCard'
import type { PreviewTarget } from './Preview'

interface Props {
  message: ChatMessage
  streamingText: string | undefined
  onOpenFile: (target: PreviewTarget) => void
  onExecuteRun: (runId: string) => void
  onCancelRun: (runId: string) => void
  onArtifacts: (names: string[]) => void
}

function stamp(ts: number): string {
  if (!ts) return ''
  return new Date(ts).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' })
}

/**
 * One message.
 *
 * `memo` with a stable `message` object is what stops the transcript from re-rendering on every
 * token: the streaming text is passed separately, so when it changes only the message that is
 * actually streaming sees a new prop. The copy button inside keeps its identity across those
 * renders — which is the fix for the label that used to flicker.
 *
 * A user turn is set in the sans face on the right of a gold rule; a Mosh turn is the serif on the
 * paper, with no bubble. That asymmetry is deliberate: an answer is a document being written, not a
 * chat bubble to be skimmed and discarded.
 */
export const Message = memo(function Message({
  message,
  streamingText,
  onOpenFile,
  onExecuteRun,
  onCancelRun,
  onArtifacts,
}: Props) {
  const isUser = message.role === 'user'
  const text = streamingText ?? message.text
  const streaming = streamingText !== undefined
  const failed = message.status === 'error'

  if (isUser) {
    return (
      <article className="turn turn-user">
        {message.skills.length > 0 && (
          <ul className="turn-skills">
            {message.skills.map((skill) => (
              <li key={skill.id}>{skill.name}</li>
            ))}
          </ul>
        )}
        <p className="turn-user-text">{text}</p>
        <span className="turn-meta">{stamp(message.ts)}</span>
      </article>
    )
  }

  return (
    <article className="turn turn-mosh" data-failed={failed || undefined}>
      <header className="turn-head">
        <span className="turn-author">{message.author || 'MOSH'}</span>
        <span className="turn-meta">{stamp(message.ts)}</span>
        {text && !streaming && (
          <span className="turn-actions">
            <CopyButton text={text} />
          </span>
        )}
      </header>

      {message.run && (
        <RunCard
          run={message.run}
          onOpenFile={onOpenFile}
          onExecute={onExecuteRun}
          onCancel={onCancelRun}
          onArtifacts={onArtifacts}
        />
      )}

      {text ? (
        <Markdown source={text} />
      ) : streaming ? (
        <p className="thinking" aria-label="Mosh is thinking">
          <span />
          <span />
          <span />
        </p>
      ) : null}

      {streaming && <span className="caret" aria-hidden="true" />}
    </article>
  )
})
