'use client'

import { useCallback, useEffect, useMemo, useRef, useState } from 'react'

import { api } from '@/lib/api'
import type { FileEntry } from '@/lib/types'

import { CopyButton } from './CopyButton'
import { IconClose, IconCode, IconEye, IconRefresh } from './icons'

/**
 * The preview panel: the produced page, rendered.
 *
 * The reported bug was "the agent doesn't run the preview" — the page was written and the panel
 * stayed empty. Three causes, all fixed here:
 *
 * 1. **Nothing opened it.** A produced file was listed but previewing required a second click on a
 *    button that only appeared for `.html`. The panel now opens on its own when a run produces a
 *    page, because a page nobody looked at is the same as a page nobody made.
 * 2. **The URL had to be guessable, and it was not.** `ArtifactFile` carries only a name, so the
 *    old code fell back to the Files tab, which lists keys. The desk's `/workspace` tree is the
 *    authority on keys, so the panel resolves a file name to a key through it rather than
 *    inventing a path.
 * 3. **The frame pointed at the desk's origin**, which refuses to be framed (`X-Frame-Options:
 *    SAMEORIGIN`, correctly). The page is served from this app's own `/preview/...` instead — see
 *    `app/preview/[...path]/route.ts`.
 *
 * The frame is sandboxed with `allow-scripts` and *without* `allow-same-origin`, so model-written
 * script cannot read this app's cookies or storage. That also means the page cannot be inspected
 * from here, which is why the "blocked images" notice is derived from the source text instead.
 */

export interface PreviewTarget {
  /** The stored key, `workspace:<chat>/<folder>/<file>`. */
  key: string
  name: string
}

interface Props {
  target: PreviewTarget | null
  onClose: () => void
}

interface RemoteProblems {
  images: number
  scripts: number
}

const ALLOWED_HOSTS = [
  'cdn.tailwindcss.com',
  'cdn.jsdelivr.net',
  'unpkg.com',
]

function remote(url: string): boolean {
  return /^https?:\/\//i.test(url)
}

function allowed(url: string): boolean {
  try {
    return ALLOWED_HOSTS.includes(new URL(url).hostname)
  } catch {
    return false
  }
}

/**
 * What the preview's own policy will drop, counted from the page's source.
 *
 * `apps/desk` counts this too (`ui/output.js`); it is repeated rather than imported because the two
 * surfaces do not share code, and a notice that says nothing when three images were blocked is
 * worse than one line of duplication. ADR 0011 is why the count exists at all: a blocked image is
 * not a broken image, it is a `0x0` element with no placeholder, so a page can look finished and be
 * missing its content.
 */
function problems(html: string): RemoteProblems {
  const found: RemoteProblems = { images: 0, scripts: 0 }
  const src = /<img\b[^>]*\bsrc\s*=\s*["']([^"']+)["']/gi
  let match: RegExpExecArray | null
  while ((match = src.exec(html))) {
    if (remote(match[1]) && !allowed(match[1])) found.images += 1
  }
  const script = /<script\b[^>]*\bsrc\s*=\s*["']([^"']+)["']/gi
  while ((match = script.exec(html))) {
    if (remote(match[1]) && !allowed(match[1])) found.scripts += 1
  }
  return found
}

export function Preview({ target, onClose }: Props) {
  const [tab, setTab] = useState<'page' | 'source'>('page')
  const [source, setSource] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [src, setSrc] = useState<string | null>(null)
  const [reload, setReload] = useState(0)
  const frame = useRef<HTMLIFrameElement>(null)
  const closeButton = useRef<HTMLButtonElement>(null)

  const load = useCallback(async (current: PreviewTarget) => {
    setError(null)
    setSource(null)
    setSrc(null)
    try {
      const file = await api.file(current.key)
      setSource(file.content)
      if (file.preview_url) {
        // The page is only framed when the desk says the route can serve it: `url_for` refuses a
        // name it cannot resolve, and framing a URL it refuses is an empty box with no message.
        setSrc(`${api.previewSrc(file.preview_url)}?v=${Date.now()}`)
      } else if (/\.html?$/i.test(current.name)) {
        setError(
          'The desk could not build a preview URL for this file. It may have been written before the page layout was introduced.',
        )
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : 'This file could not be read.')
    }
  }, [])

  useEffect(() => {
    if (!target) return
    setTab('page')
    void load(target)
  }, [target, load])

  // Escape closes the panel. A panel that traps the person on a page they did not mean to open is
  // a panel they stop opening.
  useEffect(() => {
    if (!target) return
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') onClose()
    }
    window.addEventListener('keydown', onKey)
    closeButton.current?.focus()
    return () => window.removeEventListener('keydown', onKey)
  }, [target, onClose])

  const findings = useMemo(() => (source && tab === 'page' ? problems(source) : null), [source, tab])

  if (!target) return null

  return (
    <aside className="preview" aria-label={`Preview of ${target.name}`}>
      <header className="preview-head">
        <div className="preview-title">
          <span className="preview-name" title={target.key}>
            {target.name}
          </span>
          {findings && findings.images + findings.scripts > 0 && (
            <span className="preview-note" title="The preview policy blocks these, so the page will render without them">
              {findings.images > 0 && `${findings.images} remote image${findings.images === 1 ? '' : 's'} blocked`}
              {findings.images > 0 && findings.scripts > 0 && ' · '}
              {findings.scripts > 0 && `${findings.scripts} remote script${findings.scripts === 1 ? '' : 's'} blocked`}
            </span>
          )}
        </div>
        <div className="preview-tools">
          <div className="seg" role="tablist" aria-label="Preview mode">
            <button
              role="tab"
              aria-selected={tab === 'page'}
              className="seg-item"
              onClick={() => setTab('page')}
              disabled={!src}
            >
              <IconEye size={14} />
              <span>Page</span>
            </button>
            <button
              role="tab"
              aria-selected={tab === 'source'}
              className="seg-item"
              onClick={() => setTab('source')}
            >
              <IconCode size={14} />
              <span>Source</span>
            </button>
          </div>
          {tab === 'page' && src && (
            <button
              type="button"
              className="icon-button"
              title="Reload the page"
              onClick={() => setReload((n) => n + 1)}
            >
              <IconRefresh size={15} />
            </button>
          )}
          {tab === 'source' && source && <CopyButton text={source} />}
          <button
            type="button"
            className="icon-button"
            ref={closeButton}
            onClick={onClose}
            title="Close the preview (Esc)"
          >
            <IconClose size={15} />
          </button>
        </div>
      </header>

      <div className="preview-body">
        {error && <p className="preview-error">{error}</p>}
        {!error && tab === 'page' && (
          <>
            {src ? (
              <iframe
                ref={frame}
                key={`${src}:${reload}`}
                className="preview-frame"
                src={src}
                title={target.name}
                // No `allow-same-origin`: model-written script must not be able to touch this
                // app's storage, cookies, or DOM. The two flags together would be equivalent to
                // trusting the page with the session.
                sandbox="allow-scripts allow-popups allow-forms"
                referrerPolicy="no-referrer"
              />
            ) : (
              <p className="preview-empty">This is not a page, so there is nothing to render. Open the source instead.</p>
            )}
          </>
        )}
        {!error && tab === 'source' && (
          <pre className="preview-source">
            <code>{source ?? 'Loading…'}</code>
          </pre>
        )}
        {!error && !src && !source && <p className="preview-empty">Loading…</p>}
      </div>
    </aside>
  )
}

/**
 * Resolve a produced file's name to the key the desk's tree gives it.
 *
 * `ArtifactFile` carries `name`, `lang`, `size` and `source_agent` — no path. The tree is the only
 * place that knows a chat's folders, so a name is matched inside the chat's own projects and the
 * newest match wins: two answers can both produce `index.html`, and the one belonging to the run
 * being looked at is the newest.
 */
export function resolveKey(
  tree: { chats: { name: string; projects: { name: string; files: FileEntry[] }[]; loose_files: FileEntry[] }[] } | null,
  chatId: string,
  name: string,
): string | null {
  const chat = tree?.chats.find((c) => c.name === chatId)
  if (!chat) return null
  for (const project of [...chat.projects].reverse()) {
    const hit = project.files.find((f) => f.name === name)
    if (hit) return hit.key
  }
  return chat.loose_files.find((f) => f.name === name)?.key ?? null
}
