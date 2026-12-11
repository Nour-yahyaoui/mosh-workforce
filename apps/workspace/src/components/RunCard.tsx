'use client'

import { useEffect, useRef, useState } from 'react'

import type { OrchestrationRun } from '@/lib/types'

import { IconCheck, IconEye, IconFolder, IconSpark } from './icons'
import type { PreviewTarget } from './Preview'

interface Props {
  run: OrchestrationRun
  onOpenFile: (target: PreviewTarget) => void
  onExecute: (runId: string) => void
  onCancel: (runId: string) => void
  onArtifacts: (names: string[]) => void
}

const STAGE_LABEL: Record<string, string> = {
  proposal: 'Proposed',
  downloading: 'Preparing agents',
  running: 'Working',
  merging: 'Merging',
  ready: 'Done',
  cancelled: 'Stopped',
  error: 'Failed',
}

const STATUS_TONE: Record<string, string> = {
  done: 'ok',
  running: 'live',
  downloading: 'live',
  pending: 'idle',
  ready_local: 'idle',
  error: 'bad',
}

/**
 * A workforce run, as a single line of work rather than a lab notebook.
 *
 * The old surface printed every agent, every log line and every stage into the transcript as it
 * happened, so the answer the person asked for was buried under the machinery that produced it.
 * Here the run is one card: stages as a progress strip, agents as a list that can be folded, logs
 * behind a disclosure. The files it produced get their own strip and open the preview.
 */
export function RunCard({ run, onOpenFile, onExecute, onCancel, onArtifacts }: Props) {
  const [open, setOpen] = useState(false)
  const [logOpen, setLogOpen] = useState(false)
  const announced = useRef('')
  // The stage this card first saw. A run that was already `ready` when the transcript rendered is
  // history — re-opening the app must not throw a preview panel over the conversation every time.
  // Only a run that finishes while the card is mounted opens it.
  const firstStage = useRef(run.stage)

  const pages = run.artifacts.filter((a) => a.lang === 'html')
  const answered = run.answered_agents
  const running = run.stage === 'running' || run.stage === 'downloading'

  // Open the preview the moment a run produces a page.
  //
  // This is the fix for "the agent doesn't run the preview": the page existed and the panel stayed
  // empty because opening it was a click nobody knew to make. Announced per run, not per render,
  // so a person who closes the panel does not have it reopen under them on the next poll.
  useEffect(() => {
    const first = pages[0]?.name
    if (!first) return
    if (firstStage.current === 'ready' || firstStage.current === 'cancelled') return
    const signature = `${run.id}:${first}`
    if (announced.current === signature) return
    announced.current = signature
    onArtifacts([first])
  }, [pages, run.id, onArtifacts])

  return (
    <section className="run" aria-label={`Run ${run.id}`}>
      <header className="run-head">
        <span className="run-stage" data-tone={run.stage === 'error' ? 'bad' : run.stage === 'ready' ? 'ok' : 'live'}>
          {STAGE_LABEL[run.stage] ?? run.stage}
        </span>
        <p className="run-goal" title={run.goal}>
          {run.goal}
        </p>
        <span className="run-count">
          {run.agents.length} agent{run.agents.length === 1 ? '' : 's'}
          {answered > 0 && ` · ${answered} answered`}
        </span>
      </header>

      <div className="run-progress" aria-hidden="true">
        <span style={{ width: `${Math.min(100, Math.max(3, run.progress))}%` }} />
      </div>

      {run.missing_agents.length > 0 && (
        <p className="run-note">
          Missing agents: {run.missing_agents.join(', ')} — installed on the first run.
        </p>
      )}

      <div className="run-actions">
        {run.stage === 'proposal' && (
          <button type="button" className="primary-button" onClick={() => onExecute(run.id)}>
            <IconSpark size={15} />
            <span>Run the workforce</span>
          </button>
        )}
        {running && (
          <button type="button" className="ghost-button" onClick={() => onCancel(run.id)}>
            Stop
          </button>
        )}
        <button
          type="button"
          className="ghost-button"
          onClick={() => setOpen((v) => !v)}
          aria-expanded={open}
        >
          <IconFolder size={15} />
          <span>{open ? 'Hide agents' : 'Show agents'}</span>
        </button>
        {run.logs.length > 0 && (
          <button
            type="button"
            className="ghost-button"
            onClick={() => setLogOpen((v) => !v)}
            aria-expanded={logOpen}
          >
            {logOpen ? 'Hide trace' : `Trace (${run.logs.length})`}
          </button>
        )}
      </div>

      {open && (
        <ol className="agent-list">
          {run.agents.map((agent) => (
            <li className="agent" key={agent.id} data-tone={STATUS_TONE[agent.status] ?? 'idle'}>
              <span className="agent-dot" aria-hidden="true">
                {agent.status === 'done' ? <IconCheck size={11} /> : null}
              </span>
              <div className="agent-main">
                <span className="agent-name">{agent.name}</span>
                <span className="agent-role">{agent.role}</span>
                {agent.output && <p className="agent-output">{firstLines(agent.output, 2)}</p>}
              </div>
              <span className="agent-status">{agent.status.replace('_', ' ')}</span>
            </li>
          ))}
        </ol>
      )}

      {logOpen && (
        <ol className="trace">
          {run.logs.map((log) => (
            <li key={log.id}>
              <span className="trace-kind" data-kind={log.kind}>
                {log.stage}
              </span>
              <span className="trace-text">{log.text}</span>
            </li>
          ))}
        </ol>
      )}

      {run.artifacts.length > 0 && (
        <div className="artifacts">
          {run.artifacts.map((file) => (
            <button
              type="button"
              className="artifact"
              key={`${file.source_agent}:${file.name}`}
              onClick={() => onOpenFile({ key: `name:${file.name}`, name: file.name })}
              title={file.lang === 'html' ? `Preview ${file.name}` : `Open ${file.name}`}
            >
              {file.lang === 'html' ? <IconEye size={14} /> : <IconFolder size={14} />}
              <span className="artifact-name">{file.name}</span>
              <span className="artifact-size">{Math.max(1, Math.round(file.size / 1024))} KB</span>
            </button>
          ))}
        </div>
      )}

      {run.stage === 'ready' && answered === 0 && (
        <p className="run-note is-bad">
          No agent reached a model, so nothing was written. Add a provider key in Settings, then run
          this again.
        </p>
      )}
    </section>
  )
}

function firstLines(text: string, count: number): string {
  return text
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean)
    .slice(0, count)
    .join(' · ')
    .slice(0, 220)
}
