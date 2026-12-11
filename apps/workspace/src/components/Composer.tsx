'use client'

import { useEffect, useRef, useState } from 'react'

import type { Mode, SkillFile } from '@/lib/types'

import { IconArrowUp, IconClose, IconPaperclip, IconSpark } from './icons'

interface Props {
  disabled: boolean
  busy: boolean
  mode: Mode
  onMode: (mode: Mode) => void
  skills: SkillFile[]
  attached: SkillFile[]
  onAttach: (id: string) => void
  onDetach: (id: string) => void
  onSend: (text: string) => void
  onStop?: () => void
}

const HINTS: Record<Mode, string> = {
  build: 'Describe what to build. Mosh plans it, runs the workforce and writes the files.',
  plan: 'Ask for a plan first — a decision, not a document. Nothing is built.',
}

/**
 * The composer.
 *
 * One rule carried over from the old surface because it was right: the box grows with what is
 * typed, to a ceiling, then scrolls. One rule changed: **Enter sends, Shift+Enter breaks a line**,
 * with the reverse available in Settings — the old surface picked one and the other half of the
 * people composing long prompts kept submitting them early.
 *
 * The mode switch is a two-state segmented control rather than a dropdown. There are two modes and
 * the difference decides which model runs, so it must be visible without a click.
 */
export function Composer({
  disabled,
  busy,
  mode,
  onMode,
  skills,
  attached,
  onAttach,
  onDetach,
  onSend,
  onStop,
}: Props) {
  const [text, setText] = useState('')
  const [picking, setPicking] = useState(false)
  const area = useRef<HTMLTextAreaElement>(null)
  const picker = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const node = area.current
    if (!node) return
    node.style.height = '0px'
    node.style.height = `${Math.min(node.scrollHeight, 260)}px`
  }, [text])

  useEffect(() => {
    if (!picking) return
    const onDown = (event: MouseEvent) => {
      if (!picker.current?.contains(event.target as Node)) setPicking(false)
    }
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setPicking(false)
    }
    document.addEventListener('mousedown', onDown)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('mousedown', onDown)
      document.removeEventListener('keydown', onKey)
    }
  }, [picking])

  function submit() {
    const value = text.trim()
    if (!value || disabled || busy) return
    onSend(value)
    setText('')
  }

  const unused = skills.filter((s) => !attached.some((a) => a.id === s.id))

  return (
    <div className="composer">
      {attached.length > 0 && (
        <ul className="chips" aria-label="Attached skills">
          {attached.map((skill) => (
            <li className="chip" key={skill.id}>
              <IconSpark size={13} />
              <span>{skill.name}</span>
              <button
                type="button"
                className="chip-x"
                onClick={() => onDetach(skill.id)}
                aria-label={`Detach ${skill.name}`}
              >
                <IconClose size={12} />
              </button>
            </li>
          ))}
        </ul>
      )}

      <div className={`composer-box ${busy ? 'is-busy' : ''}`} data-mode={mode}>
        <textarea
          ref={area}
          className="composer-input"
          value={text}
          rows={1}
          placeholder={HINTS[mode]}
          aria-label="Message Mosh"
          onChange={(event) => setText(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'Enter' && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault()
              submit()
            }
          }}
        />
        <div className="composer-bar">
          <div className="composer-left">
            <div className="seg" role="radiogroup" aria-label="Mode">
              <button
                role="radio"
                aria-checked={mode === 'build'}
                className="seg-item"
                onClick={() => onMode('build')}
                title="Build: plan, run the workforce, write files"
              >
                Build
              </button>
              <button
                role="radio"
                aria-checked={mode === 'plan'}
                className="seg-item"
                onClick={() => onMode('plan')}
                title="Plan: a decision, not a document"
              >
                Plan
              </button>
            </div>

            <div className="picker-wrap" ref={picker}>
              <button
                type="button"
                className="ghost-button"
                onClick={() => setPicking((v) => !v)}
                aria-expanded={picking}
                aria-haspopup="listbox"
                disabled={skills.length === 0}
                title={skills.length === 0 ? 'Upload a skill first' : 'Attach a skill to this turn'}
              >
                <IconPaperclip size={15} />
                <span>Skill</span>
              </button>
              {picking && (
                <div className="picker" role="listbox" aria-label="Skills">
                  {unused.length === 0 ? (
                    <p className="picker-empty">Every skill is attached.</p>
                  ) : (
                    unused.map((skill) => (
                      <button
                        key={skill.id}
                        role="option"
                        aria-selected={false}
                        className="picker-item"
                        onClick={() => {
                          onAttach(skill.id)
                          setPicking(false)
                        }}
                      >
                        <span>{skill.name}</span>
                        <span className="picker-meta">{Math.max(1, Math.round(skill.size / 1024))} KB</span>
                      </button>
                    ))
                  )}
                </div>
              )}
            </div>
          </div>

          {busy && onStop ? (
            <button type="button" className="send-button is-stop" onClick={onStop} title="Stop this answer">
              <span className="stop-square" />
              <span className="u-visually-hidden">Stop</span>
            </button>
          ) : (
            <button
              type="button"
              className="send-button"
              onClick={submit}
              disabled={disabled || !text.trim()}
              title="Send (Enter)"
            >
              <IconArrowUp size={17} />
              <span className="u-visually-hidden">Send</span>
            </button>
          )}
        </div>
      </div>
      <p className="composer-hint">
        {busy ? 'Mosh is working. Enter stays disabled until the answer finishes.' : 'Enter sends · Shift+Enter for a new line'}
      </p>
    </div>
  )
}
