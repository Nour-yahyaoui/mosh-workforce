'use client'

import { useEffect, useState } from 'react'
import { api } from '@/lib/api'

const KEYWORDS = new Set([
  'fn', 'let', 'mut', 'const', 'use', 'async', 'await', 'pub', 'struct', 'impl',
  'enum', 'match', 'if', 'else', 'for', 'while', 'return', 'true', 'false', 'null',
  'move', 'ref', 'self', 'crate', 'mod', 'where', 'as', 'in', 'break', 'continue',
  'static', 'trait', 'dyn',
])

function tokClass(w: string): string {
  const t = w.trim()
  if (t === '') return ''
  if (/^["'`]/.test(t) || /["'`]$/.test(t)) return 'tok-str'
  if (/^\/\//.test(t) || /^#/.test(t) || /^\/\*/.test(t)) return 'tok-com'
  if (/^\d/.test(t)) return 'tok-num'
  if (KEYWORDS.has(t)) return 'tok-kw'
  if (/^[{}()[\];,.:=+\-*/<>!?]+$/.test(t)) return 'tok-punct'
  return ''
}

type FileState = 'idle' | 'loading' | 'done' | 'error' | 'binary'

export default function FilesView() {
  const [files, setFiles] = useState<string[]>([])
  const [selected, setSelected] = useState('')
  const [content, setContent] = useState('')
  const [state, setState] = useState<FileState>('idle')

  useEffect(() => {
    let cancelled = false
    ;(async () => {
      try {
        const r = await api.listFiles()
        if (!cancelled) setFiles(r.files || [])
      } catch (e) {
        if (cancelled) return
        setState('error')
        setContent('⚠ ' + (e instanceof Error ? e.message : String(e)))
      }
    })()
    return () => {
      cancelled = true
    }
  }, [])

  async function open(name: string) {
    setSelected(name)
    setContent('')
    setState('loading')
    try {
      const r = await api.getFile(name)
      if ('blob' in r) {
        const url = URL.createObjectURL(r.blob)
        const a = document.createElement('a')
        a.href = url
        a.download = name
        a.click()
        URL.revokeObjectURL(url)
        setState('binary')
        setContent('Downloaded ' + name + ' (' + r.blob.size + ' bytes).')
        return
      }
      setContent(r.content || '')
      setState('done')
    } catch (e) {
      setContent('⚠ ' + (e instanceof Error ? e.message : String(e)))
      setState('error')
    }
  }

  // Render the text as per-word spans so code tokens can be highlighted.
  const words = content.split(/(\s+)/).filter((w) => w !== '')

  return (
    <div className="view" style={{ padding: 16 }}>
      <div className="split">
        <div className="col">
          <h3
            style={{
              fontSize: 11,
              letterSpacing: 1.5,
              color: 'var(--muted)',
              textTransform: 'uppercase',
              marginBottom: 10,
            }}
          >
            Files · {files.length}
          </h3>
          <div className="list">
            {files.map((f) => (
              <button
                key={f}
                type="button"
                className={`list-item${selected === f ? ' active' : ''}`}
                onClick={() => open(f)}
              >
                <div className="li-head">
                  <span className="li-name">{f}</span>
                </div>
              </button>
            ))}
          </div>
        </div>

        <div className="col">
          <div
            className="card"
            style={{ flex: 1, display: 'flex', flexDirection: 'column', minHeight: 0 }}
          >
            <div className="row" style={{ marginBottom: 10 }}>
              <b style={{ fontSize: 14 }}>{selected || 'Display'}</b>
              {state && <span className="tag">{state}</span>}
            </div>
            <div
              className={`reply${!content && state === 'idle' ? ' empty' : ''}`}
              style={{ fontFamily: 'var(--mono)', fontSize: 13, lineHeight: 1.7 }}
            >
              {!content && state === 'idle' ? (
                'Open a file to view it.'
              ) : !content && state === 'loading' ? (
                'Loading…'
              ) : (
                words.map((w, i) => (
                  <span key={i} className={`word ${tokClass(w)}`}>
                    {w}
                  </span>
                ))
              )}
            </div>
          </div>
        </div>
      </div>

      {/* token colors, scoped to this view in the Vue original */}
      <style>{`
        .tok-kw { color: #c084fc; }
        .tok-str { color: #86efac; }
        .tok-com { color: #64748b; font-style: italic; }
        .tok-num { color: #fbbf24; }
        .tok-punct { color: #7dd3fc; }
        .word { white-space: pre-wrap; }
      `}</style>
    </div>
  )
}
