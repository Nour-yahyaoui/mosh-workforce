'use client'

import { useEffect, useState } from 'react'
import { api } from '@/lib/api'
import type { Tool } from '@/lib/types'

const SAMPLES: Record<string, string> = {
  text_stats: '{"text":"Mosh is a Rust-native AI workforce operating system."}',
  json_tool:
    '{"json":"{\\"name\\":\\"Mosh\\",\\"agents\\":[\\"support\\",\\"research\\"]}","mode":"pretty"}',
  markdown_strip:
    '{"markdown":"# Mosh\\n\\n**One brain**, a *workforce*.\\n\\n## Layers\\n- Core\\n- Agents"}',
  slugify: '{"text":"Mosh — The AI Workforce OS!","sep":"-"}',
  case_convert: '{"text":"hello world from mosh","to":"snake"}',
  base64_codec: '{"data":"Hello Mosh","mode":"encode"}',
  url_codec: '{"data":"Mosh brain? q=1","mode":"encode"}',
  word_freq: '{"text":"the mosh brain the mosh workforce","top":3}',
  text_diff: '{"a":"one\\ntwo\\nthree","b":"one\\ntwo\\nfour"}',
  random_gen: '{"kind":"uuid"}',
}

type RunState = 'idle' | 'running' | 'done' | 'error'

export default function ToolsView() {
  const [tools, setTools] = useState<Tool[]>([])
  const [selected, setSelected] = useState<Tool | null>(null)
  const [argsText, setArgsText] = useState('')
  const [result, setResult] = useState('')
  const [state, setState] = useState<RunState>('idle')

  useEffect(() => {
    let cancelled = false
    ;(async () => {
      try {
        const r = await api.listTools()
        if (!cancelled) setTools(r.tools || [])
      } catch (e) {
        if (cancelled) return
        setState('error')
        setResult('⚠ ' + (e instanceof Error ? e.message : String(e)))
      }
    })()
    return () => {
      cancelled = true
    }
  }, [])

  function select(t: Tool) {
    setSelected(t)
    setResult('')
    setState('idle')
    setArgsText(SAMPLES[t.id] || '{}')
  }

  async function run() {
    if (!selected || state === 'running') return
    let args: Record<string, unknown>
    try {
      args = JSON.parse(argsText || '{}')
    } catch (e) {
      setResult('⚠ Invalid JSON: ' + (e instanceof Error ? e.message : String(e)))
      setState('error')
      return
    }
    setState('running')
    setResult('Running ' + selected.id + '…')
    try {
      const r = await api.runTool(selected.id, args)
      setResult(JSON.stringify(r.result, null, 2))
      setState('done')
    } catch (e) {
      setResult('⚠ ' + (e instanceof Error ? e.message : String(e)))
      setState('error')
    }
  }

  function fillSample() {
    if (selected && SAMPLES[selected.id]) setArgsText(SAMPLES[selected.id])
  }

  return (
    <div className="view" style={{ padding: 0 }}>
      <div className="split" style={{ padding: 16 }}>
        {/* tool list */}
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
            Tool ecosystem · {tools.length}
          </h3>
          <div className="list">
            {tools.map((t) => (
              <button
                key={t.id}
                type="button"
                className={`list-item${selected?.id === t.id ? ' active' : ''}`}
                onClick={() => select(t)}
              >
                <div className="li-head">
                  <span className="li-name">{t.name}</span>
                  <span className="li-cat">{t.category}</span>
                </div>
                <div className="li-desc">{t.description}</div>
              </button>
            ))}
          </div>
        </div>

        {/* runner */}
        <div className="col">
          <div
            className="card"
            style={{ flex: 1, display: 'flex', flexDirection: 'column', minHeight: 0 }}
          >
            <div className="row" style={{ marginBottom: 6 }}>
              <b style={{ fontSize: 14 }}>{selected?.name || '—'}</b>
              {selected && <span className="tag">{selected.id}</span>}
              {state && <span className="tag" style={{ marginLeft: 'auto' }}>{state}</span>}
            </div>
            <p style={{ fontSize: 12, color: 'var(--muted)', marginBottom: 10 }}>
              {selected?.description || 'Select a tool to see its parameters.'}
            </p>

            <textarea
              value={argsText}
              onChange={(e) => setArgsText(e.target.value)}
              placeholder={selected ? 'Arguments as JSON' : 'Select a tool first'}
              style={{ fontFamily: 'var(--mono)', fontSize: 12, minHeight: 110 }}
              disabled={!selected}
            />

            <div className="row" style={{ marginTop: 10 }}>
              <button className="btn" onClick={run} disabled={!selected || state === 'running'}>
                Run tool
              </button>
              <button className="btn ghost" onClick={fillSample} disabled={!selected}>
                Fill sample
              </button>
            </div>

            <div
              className={`reply${!result ? ' empty' : ''}${
                state === 'running' ? ' loading' : ''
              }${state === 'error' ? ' error' : ''}`}
              style={{ marginTop: 10, fontFamily: 'var(--mono)', fontSize: 12, whiteSpace: 'pre-wrap' }}
            >
              {result || (state === 'running' ? 'Running…' : 'The tool result will appear here.')}
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
