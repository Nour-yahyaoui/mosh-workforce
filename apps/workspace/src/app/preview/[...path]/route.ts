// `/preview/{chat}/{folder}/{file}` → the desk's own preview route.
//
// The generated page has to be served from an origin the workspace can frame, and it has to be
// served as *that origin's* document so its own relative `<link href="styles.css">` resolves. That
// is why this is a rewrite rather than an iframe pointing at :3000: the desk sends
// `X-Frame-Options: SAMEORIGIN` and `frame-ancestors 'self'` (correctly — the page is model-written
// code), so a frame from :3200 would be refused by the browser and the person would see an empty
// box with no error, which is the bug this replaces.
//
// The desk's document-level security headers are deliberately *not* copied: they name the desk's
// origin. The preview is sandboxed by the iframe (`allow-scripts`, no `allow-same-origin`) and by
// the CSP this route sets for it, so the page still cannot reach this app's storage or cookies.

import type { NextRequest } from 'next/server'

import { deskBase } from '@/lib/desk'

export const dynamic = 'force-dynamic'
export const runtime = 'nodejs'

/** The policy `apps/desk/src/preview.rs` applies to a generated page, restated for this origin. */
const PREVIEW_CSP = [
  "default-src 'none'",
  // The four pinned libraries the builder prompt allows, and nothing else.
  "script-src 'unsafe-inline' https://cdn.tailwindcss.com https://cdn.jsdelivr.net https://unpkg.com",
  "style-src 'unsafe-inline' https://cdn.jsdelivr.net https://unpkg.com https://cdn.tailwindcss.com",
  "img-src data: blob:",
  "font-src data:",
  "connect-src 'none'",
  "form-action 'none'",
  "base-uri 'none'",
].join('; ')

async function handle(req: NextRequest, ctx: { params: Promise<{ path: string[] }> }) {
  const { path } = await ctx.params
  const safe = path.filter(Boolean)
  // Three segments at most (`chat/folder/file`), or two for the older flat layout. A `..` in any
  // of them is refused here as well as at the desk: two gates, because this one is the cheap one.
  if (safe.length < 2 || safe.length > 3 || safe.some((s) => s === '..' || s.includes('/'))) {
    return new Response('Not found', { status: 404 })
  }
  const url = `${deskBase()}/api/desk/preview/${safe.map(encodeURIComponent).join('/')}`
  let upstream: Response
  try {
    upstream = await fetch(url, { cache: 'no-store', signal: req.signal })
  } catch {
    return new Response(
      `<pre style="font:14px ui-monospace;padding:24px">Cannot reach mosh-desk at ${deskBase()}.</pre>`,
      { status: 502, headers: { 'content-type': 'text/html; charset=utf-8' } },
    )
  }
  if (!upstream.ok || !upstream.body) {
    return new Response(`<!doctype html><meta charset="utf-8"><title>Not found</title>
<pre style="font:14px ui-monospace;padding:24px">The desk has no file at that path (HTTP ${upstream.status}).</pre>`,
      { status: upstream.status, headers: { 'content-type': 'text/html; charset=utf-8' } })
  }
  const headers = new Headers()
  headers.set('content-type', upstream.headers.get('content-type') ?? 'text/html; charset=utf-8')
  headers.set('content-security-policy', PREVIEW_CSP)
  headers.set('x-content-type-options', 'nosniff')
  headers.set('referrer-policy', 'no-referrer')
  headers.set('cache-control', 'no-store')
  return new Response(upstream.body, { status: 200, headers })
}

export const GET = handle
