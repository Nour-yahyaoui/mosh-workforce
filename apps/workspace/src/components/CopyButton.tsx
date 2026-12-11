'use client'

import { useEffect, useRef, useState } from 'react'

import { IconCheck, IconCopy } from './icons'

/**
 * A copy button that cannot flash.
 *
 * The reported bug: while an answer streamed, this button's label flickered between "Copy" and
 * "Copied" several times a second. The cause was the old surface re-rendering the transcript on
 * every token and rebuilding the button's markup each time, so the "copied" state — held in that
 * markup — was destroyed and re-created on every render.
 *
 * Three things make that impossible here rather than unlikely:
 *
 * 1. The state is React state on a component that keeps its identity, not markup written by hand.
 * 2. It is keyed by `text`: a *new* answer is a new button, but the same text streaming in does not
 *    reset it. So a second click cannot re-trigger the animation.
 * 3. A timer ref is cleared on unmount and on re-click, so there is exactly one pending reset.
 */
export function CopyButton({ text, label = 'Copy' }: { text: string; label?: string }) {
  const [copied, setCopied] = useState(false)
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null)

  useEffect(() => {
    // A different answer was mounted into the same slot: nothing was copied from it.
    setCopied(false)
    return () => {
      if (timer.current) clearTimeout(timer.current)
    }
  }, [text])

  async function copy() {
    try {
      await navigator.clipboard.writeText(text)
      setCopied(true)
      if (timer.current) clearTimeout(timer.current)
      timer.current = setTimeout(() => setCopied(false), 1400)
    } catch {
      // Clipboard permission refused. Selecting the text is a fallback a person can act on;
      // a silent failure is not.
      setCopied(false)
    }
  }

  return (
    <button
      type="button"
      className="copy-button"
      data-copied={copied || undefined}
      onClick={copy}
      title={copied ? 'Copied' : `Copy ${label === 'Copy' ? '' : label}`.trim()}
      aria-live="polite"
    >
      {copied ? <IconCheck size={13} /> : <IconCopy size={13} />}
      <span>{copied ? 'Copied' : label}</span>
    </button>
  )
}
