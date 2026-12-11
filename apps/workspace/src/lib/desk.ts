// The one road from this app to `mosh-desk`.
//
// The desk refuses a write whose `Origin` header is not its own (see `apps/desk/src/auth.rs`), so
// a browser on :3200 calling :3000 directly is refused before any handler runs — and it should be,
// that rule is what stops a page on another origin from driving someone's workspace. Two
// consequences shape everything here:
//
// 1. **The browser never calls the desk.** It calls `/desk/*` on this app, and this route handler
//    forwards server-side, where there is no browser `Origin` to get wrong.
// 2. **The desk's address is a server-side setting.** It comes from `MOSH_DESK_URL`, not from the
//    browser, so the token and URL in a config request are the same facts the desk holds.
//
// What this is *not*: an open proxy. The forwarding path is built from a client-supplied path that
// is checked to start with `/api/desk/`, so the route cannot be walked onto `/auth/` or `/agents`,
// and it never forwards to another host.

import type { NextRequest } from 'next/server'

/** The desk this workspace talks to. */
export function deskBase(): string {
  const configured = process.env.MOSH_DESK_URL?.trim()
  if (configured) return configured.replace(/\/+$/, '')
  return 'http://127.0.0.1:3000'
}

/**
 * Whether a request path may be forwarded.
 *
 * Allow-list, not a deny-list: the desk has routes that mint sessions (`/auth/login`), serve the
 * old embedded page (`/`) and expose the agent gateway (`/agents`), and none of them belong behind
 * a proxy that anyone who can reach this app may use.
 */
export function forwardable(path: string): boolean {
  if (!path.startsWith('/api/desk/')) return false
  // A path is a path, not a URL: `//host` would make `new URL` resolve to another origin.
  if (path.startsWith('/api/desk//')) return false
  return !path.includes('..')
}

/** Build the upstream URL for one forwarded request. */
export function upstreamUrl(path: string, search: string): string {
  return `${deskBase()}${path}${search}`
}

export interface Forwarded {
  status: number
  headers: Headers
  body: ReadableStream<Uint8Array> | null
}

/**
 * Forward one request and hand back the raw response.
 *
 * The body is streamed rather than buffered: a chat stream is a `text/event-stream` that stays
 * open for as long as the answer takes, and buffering it would deliver a two-minute answer in one
 * piece at the end, which is exactly the behaviour the old surface was criticised for.
 */
export async function forward(req: NextRequest, path: string, body?: BodyInit | null): Promise<Forwarded> {
  if (!forwardable(path)) {
    return {
      status: 400,
      headers: new Headers({ 'content-type': 'application/json' }),
      body: new Response(JSON.stringify({ error: 'This path cannot be proxied' })).body,
    }
  }
  const method = req.method
  const headers = new Headers()
  // Only the two headers the desk actually reads across a proxy. Forwarding the browser's
  // `Cookie`/`Origin` wholesale would hand the desk someone else's session and make the same-origin
  // check meaningless.
  headers.set('accept', req.headers.get('accept') ?? 'application/json')
  const contentType = req.headers.get('content-type')
  if (contentType) headers.set('content-type', contentType)
  const intent = req.headers.get('x-mosh-neon-intent')
  if (intent) headers.set('x-mosh-neon-intent', intent)
  // The desk's session. In production it authorises every call; in a development desk with auth
  // disabled it is simply absent. Forwarding it is also what makes sign-out work from here: the
  // desk drops the row for the cookie it is given.
  const cookie = req.headers.get('cookie')
  if (cookie) headers.set('cookie', cookie)

  let upstream: Response
  try {
    upstream = await fetch(upstreamUrl(path, req.nextUrl.search), {
      method,
      headers,
      body: method === 'GET' || method === 'HEAD' ? undefined : (body ?? undefined),
      // No caching: every one of these answers is about the current state of a conversation.
      cache: 'no-store',
      // A stream that outlives the fetch's own default; the desk holds one open per answer.
      signal: req.signal,
    })
  } catch (error) {
    const message =
      error instanceof Error && error.name === 'AbortError'
        ? 'The workspace closed the connection'
        : `Cannot reach mosh-desk at ${deskBase()}. Start it with \`make desk\`, or set MOSH_DESK_URL.`
    return {
      status: 502,
      headers: new Headers({ 'content-type': 'application/json' }),
      body: new Response(JSON.stringify({ error: message })).body,
    }
  }
  return { status: upstream.status, headers: upstream.headers, body: upstream.body }
}
