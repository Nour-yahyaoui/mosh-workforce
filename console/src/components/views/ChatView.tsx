'use client'

import { useEffect, useRef, useState } from 'react'
import { streamChat } from '@/lib/api'

type StreamStatus = 'streaming' | 'done' | 'error'

type Message = {
  id: number
  role: 'user' | 'assistant'
  text: string
  status?: StreamStatus
}

let _mid = 0

export default function ChatView() {
  const [messages, setMessages] = useState<Message[]>([])
  const [input, setInput] = useState('')
  const [sending, setSending] = useState(false)
  const messagesEl = useRef<HTMLDivElement>(null)
  const cancelRef = useRef<(() => void) | null>(null)
  const frameRef = useRef<number | null>(null)

  // Scroll the transcript to the bottom, at most once per animation frame.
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
    }
  }, [])

  function send() {
    const msg = input.trim()
    if (!msg || sending) return
    setInput('')
    setSending(true)

    const userId = ++_mid
    const assistantId = ++_mid
    setMessages((prev) => [
      ...prev,
      { id: userId, role: 'user', text: msg },
      { id: assistantId, role: 'assistant', text: '', status: 'streaming' },
    ])
    requestScroll()

    // Batch incoming words into a single React update per frame so a long
    // reply stays smooth instead of re-rendering per token.
    let pending = ''
    let raf: number | null = null
    const flush = () => {
      raf = null
      if (!pending) return
      const chunk = pending
      pending = ''
      setMessages((prev) =>
        prev.map((m) => (m.id === assistantId ? { ...m, text: m.text + chunk } : m)),
      )
      requestScroll()
    }

    cancelRef.current = streamChat(msg, {
      onWord(word) {
        if (!word) return
        pending += word
        if (raf == null) raf = requestAnimationFrame(flush)
      },
      onDone() {
        if (raf != null) cancelAnimationFrame(raf)
        raf = null
        // Flush anything left, then mark the stream complete.
        const rest = pending
        pending = ''
        setMessages((prev) =>
          prev.map((m) =>
            m.id === assistantId ? { ...m, text: m.text + rest, status: 'done' } : m,
          ),
        )
        requestScroll()
        setSending(false)
        cancelRef.current = null
      },
      onError(err) {
        if (raf != null) cancelAnimationFrame(raf)
        raf = null
        pending = ''
        setMessages((prev) =>
          prev.map((m) =>
            m.id === assistantId ? { ...m, text: (m.text ? m.text + '\n' : '') + '⚠ ' + err, status: 'error' } : m,
          ),
        )
        setSending(false)
        cancelRef.current = null
      },
    })
  }

  return (
    <div className="view" style={{ padding: 0 }}>
      <div className="messages" ref={messagesEl} style={{ padding: '16px 18px' }}>
        {messages.map((m) => (
          <div key={m.id} className={`msg ${m.role}`}>
            <div className="who">{m.role === 'user' ? 'YOU' : 'MOSH'}</div>
            <div className={`bubble${m.status === 'streaming' && !m.text ? ' typing' : ''}`}>
              {m.status === 'streaming' && !m.text ? (
                <>
                  <span />
                  <span />
                  <span />
                </>
              ) : (
                m.text
              )}
            </div>
          </div>
        ))}
        {messages.length === 0 && (
          <div className="reply empty" style={{ margin: 'auto' }}>
            Ask the Mosh leader brain anything. Your conversation streams word by word.
          </div>
        )}
      </div>

      <div className="composer" style={{ padding: '12px 18px 16px' }}>
        <textarea
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder="Ask the Mosh brain anything…"
          onKeyDown={(e) => {
            if (e.key === 'Enter' && !e.shiftKey) {
              e.preventDefault()
              send()
            }
          }}
        />
        <button className="btn" onClick={send} disabled={sending || !input.trim()}>
          Send
        </button>
      </div>
    </div>
  )
}
