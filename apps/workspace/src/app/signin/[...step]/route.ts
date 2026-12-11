// Signing in, from the workspace's own address.
//
// The desk's sign-in cannot be reached from here the obvious way. `/auth/login` is not a page: it
// redirects to the brain, which redirects to GitHub, which redirects back to the desk's *own*
// origin (`http://127.0.0.1:3000/auth/callback`). Three consequences, and all three are why this
// file exists:
//
// 1. The login comes back to *the address it was started for*, and it must come back here. A
//    cookie is filed by host and path, not by port, so a loopback desk and this app share one —
//    but a deployment on another hostname does not, and either way the browser that finishes the
//    sign-in has to be looking at this app afterwards. `return_to` is re-pointed at this origin
//    (see `/start`), which is exactly what `MOSH_DESK_PUBLIC_URL` tells the desk from its side.
// 2. `MOSH_AUTH_DISABLED=1` is the loopback development desk (see `make desk`): there is no
//    account, nothing to sign in to, and a sign-in button would be a lie.
// 3. When the desk *does* have accounts, `GET /` answers with the sign-in page itself — a page
//    that cannot render inside this app.
//
// So: start the flow against the desk, come back to `/signin/callback` here, and hand the desk's
// cookie to *this* origin on the way out. The cookie is the session; its value is opaque to this
// app, which never reads or stores it.
//
// What this is not: an account system. It creates nothing, decides nothing and trusts nothing.
// Every question about who a person is remains the desk's to answer.

import type { NextRequest } from 'next/server'

import { deskBase, forwardable } from '@/lib/desk'

export const dynamic = 'force-dynamic'
export const runtime = 'nodejs'

/**
 * Leaving is a POST from the settings sheet, so a link, a prefetch or a page load cannot sign a
 * person out by accident.
 */
export async function POST(req: NextRequest, ctx: { params: Promise<{ step: string[] }> }) {
  const { step } = await ctx.params
  const path = `/${step.filter(Boolean).join('/')}`
  if (path !== '/leave') return new Response('Not found', { status: 404 })
  return GET(req, ctx)
}

/** The desk routes this file needs. Both are public on the desk; neither is proxyable. */
const LOGIN = '/auth/login'
const CALLBACK = '/auth/callback'

function desk(path: string): string {
  return `${deskBase()}${path}`
}

/**
 * Carry a `Set-Cookie` meant for the desk onto this origin.
 *
 * Only a name and a value survive. The desk's `Secure` flag is right for its own scheme and wrong
 * for a loopback development pair, and its `Domain` — if it ever sets one — would silently fail to
 * apply here. Re-emitting the cookie with this app's own defaults is what makes the session usable
 * from the surface that set it.
 */
function adopt(cookie: string, request: NextRequest): string {
  const [pair, ...attributes] = cookie.split(';').map((part) => part.trim())
  const eq = pair.indexOf('=')
  if (eq < 1) return ''
  const name = pair.slice(0, eq)
  const value = pair.slice(eq + 1)
  const maxAge = attributes.find((attribute) => attribute.toLowerCase().startsWith('max-age='))
  // `Secure` is decided by the scheme the browser actually used, not by the hostname. The first
  // version keyed it on `127.0.0.1` vs `localhost`, which put `Secure` on a cookie arriving over
  // plain HTTP — and a browser discards that silently, so sign-in failed with a message about a
  // missing cookie while the cookie was right there in the response.
  const parts = [pair, 'Path=/', 'HttpOnly', 'SameSite=Lax']
  if (request.nextUrl.protocol === 'https:') parts.push('Secure')
  if (maxAge) {
    parts.push(maxAge)
  } else if (value === '') {
    // A cleared cookie has no max-age; without one it becomes a session cookie that lives until
    // the tab closes, which is the opposite of cleared.
    parts.push('Max-Age=0')
  }
  return parts.join('; ')
}

/**
 * Where this app is, as a browser sees it.
 *
 * `req.nextUrl.origin` is not it: a server bound to `0.0.0.0` — which is how this app is started,
 * and how a live preview reaches it — reports `http://0.0.0.0:3200`, an address no browser can
 * return to. The `Host` header is the address the browser typed, and the scheme comes from the
 * proxy's `x-forwarded-proto` when there is one.
 */
function publicOrigin(req: NextRequest): string {
  const host = req.headers.get('x-forwarded-host') ?? req.headers.get('host')
  const proto =
    req.headers.get('x-forwarded-proto')?.split(',')[0]?.trim() ??
    (req.nextUrl.protocol === 'https:' ? 'https' : 'http')
  return host ? `${proto}://${host}` : req.nextUrl.origin
}

/** Drop this origin's copy of the desk's session cookie. */
function forget(req: NextRequest, name = 'mosh_desk_account'): string {
  return adopt(`${name}=; Max-Age=0`, req) || `${name}=; Path=/; Max-Age=0; SameSite=Lax`
}

export async function GET(req: NextRequest, ctx: { params: Promise<{ step: string[] }> }) {
  const { step } = await ctx.params
  const path = `/${step.filter(Boolean).join('/')}`

  // A path that is not one of the steps is not ours, and must not become a proxy.
  if (path !== '/start' && path !== '/callback' && path !== '/leave') {
    return new Response('Not found', { status: 404 })
  }
  if (forwardable(path)) {
    // Defensive: if the allow-list ever grows to cover auth, this route must not shadow it.
    return new Response('Not found', { status: 404 })
  }

  if (path === '/leave') {
    // The desk's logout is a write, and the desk refuses a write whose `Origin` is not its own —
    // this app's origin never is. So the call is made from here, where no `Origin` is sent, with
    // the person's cookie; the desk drops the session that cookie names and clears the cookie.
    const headers = new Headers({ location: '/' })
    try {
      const upstream = await fetch(desk('/auth/logout'), {
        method: 'POST',
        cache: 'no-store',
        headers: req.headers.get('cookie') ? { cookie: req.headers.get('cookie') as string } : {},
      })
      for (const cookie of upstream.headers.getSetCookie()) {
        const adopted = adopt(cookie, req)
        if (adopted) headers.append('set-cookie', adopted)
      }
    } catch {
      // The desk being unreachable must not trap someone in a session they asked to leave: the
      // local cookie is still cleared, and the desk's session expires on its own.
    }
    if (!headers.has('set-cookie')) headers.append('set-cookie', forget(req))
    return new Response(null, { status: 303, headers })
  }

  if (path === '/start') {
    // The desk would send the browser to the brain with `return_to=<its own origin>/auth/callback`.
    // That lands the login — and the session — on the desk's address, where this app cannot use it,
    // and the browser would end up looking at the old page. So the query is built here instead,
    // with this app's own `/signin/callback`. Everything after that hop is the desk's: its
    // `challenge` pairing, the brain's provider, GitHub.
    //
    // This is not a guess at a private protocol. `Own_origin` in the desk says the same thing from
    // the other side: when the surface in front of a desk is the surface the browser is on, the
    // desk has to be told that address (`MOSH_DESK_PUBLIC_URL`), and its sign-in follows it. A
    // deployment that sets it gets the same round trip from the desk's own button.
    let exchange: Response
    try {
      exchange = await fetch(desk(LOGIN), { redirect: 'manual', cache: 'no-store' })
    } catch {
      return new Response('The desk could not be reached to start a sign-in.', { status: 502 })
    }
    if (exchange.status < 300 || exchange.status >= 400) {
      return new Response('The desk did not start a sign-in.', { status: 502 })
    }
    const location = exchange.headers.get('location')
    if (!location) return new Response('The desk did not say where to sign in.', { status: 502 })
    // The desk's redirect already carries `challenge` and `desk_state` for the pending login whose
    // cookie it just set. Only `return_to` is replaced; everything else is the desk's own pairing
    // and must survive unchanged, or the callback comes back for a login that does not exist.
    const target = new URL(location)
    target.searchParams.set('return_to', `${publicOrigin(req)}/signin/callback`)
    const headers = new Headers({ location: target.toString() })
    for (const cookie of exchange.headers.getSetCookie()) {
      const adopted = adopt(cookie, req)
      if (adopted) headers.append('set-cookie', adopted)
    }
    return new Response(null, { status: 302, headers })
  }

  // The callback: GitHub's `code` and the desk's `state`, handed to the desk as-is. The desk
  // decides whether they are valid; this app only carries them.
  const query = req.nextUrl.search || ''
  let upstream: Response
  try {
    upstream = await fetch(desk(`${CALLBACK}${query}`), {
      redirect: 'manual',
      cache: 'no-store',
      headers: req.headers.get('cookie') ? { cookie: req.headers.get('cookie') as string } : {},
    })
  } catch {
    return new Response('The desk could not be reached to finish the sign-in.', { status: 502 })
  }

  const headers = new Headers()
  for (const cookie of upstream.headers.getSetCookie()) {
    const adopted = adopt(cookie, req)
    if (adopted) headers.append('set-cookie', adopted)
  }

  // The desk answers the callback with a redirect home on success, and a 400 whose body names the
  // fault on failure. Both are turned into a page at this address.
  if (upstream.status >= 300 && upstream.status < 400) {
    headers.set('location', '/')
    return new Response(null, { status: 302, headers })
  }
  const text = await upstream.text()
  let message = 'The sign-in did not complete.'
  try {
    const body = JSON.parse(text) as { error?: string }
    if (body.error) message = body.error
  } catch {
    /* Not JSON: keep the generic sentence rather than pasting a body into the page. */
  }
  headers.set('content-type', 'text/html; charset=utf-8')
  return new Response(back(message), { status: 400, headers })
}

/** A minimal, self-contained page: it must not depend on the app having loaded to say why. */
function back(message: string): string {
  const escaped = message
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
  return `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="referrer" content="no-referrer"><title>Sign in · Mosh</title><style>body{margin:0;min-height:100dvh;display:grid;place-items:center;background:#0a0a0b;color:#fafafa;font:16px/1.6 system-ui,sans-serif}main{max-width:460px;padding:32px}h1{font-size:24px;line-height:1.25;margin:0 0 12px}p{color:#a1a1aa;margin:0 0 24px}a{display:inline-block;padding:11px 18px;background:#fafafa;color:#09090b;border-radius:9px;text-decoration:none;font-weight:600}</style><main><h1>The sign-in did not complete</h1><p>${escaped}</p><a href="/signin/start">Try again</a></main></html>`
}
