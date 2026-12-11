// `/desk/api/desk/...` → `http://mosh-desk:3000/api/desk/...`
//
// One catch-all route handler for every desk call, because the alternative is twenty files that
// each re-implement the same "read the body, forward, stream the answer" and disagree about one of
// them. The path is checked in `desk.ts` before anything is sent.
//
// Two things cross back, in both directions, and both matter:
//
// - **The session cookies.** The desk signs a person in with `mosh_desk_account` and, mid-login,
//   `mosh_desk_login`. The browser holds them for this app's origin; this handler passes them on.
//   Without this, a signed-in person's workspace would be permanently 401 — the browser would
//   hold a session the desk never sees.
// - **The desk's refusal.** A signed-out desk answers `401 {"error":"…","login_url":"/auth/login"}`.
//   That is not a network failure and must not be reported as one: the surface says "sign in", not
//   "cannot reach the desk".

import type { NextRequest } from 'next/server'

import { forward } from '@/lib/desk'

export const dynamic = 'force-dynamic'
export const runtime = 'nodejs'

async function handle(req: NextRequest, ctx: { params: Promise<{ path: string[] }> }) {
  const { path } = await ctx.params
  // `[...path]` already carries the whole tail, `api/desk` included, because this app calls
  // `/desk/api/desk/...` — see `lib/api.ts`. Rebuilding it from segments rather than reading the
  // URL keeps a doubled slash or an encoded `..` from surviving into the upstream request, but the
  // prefix must not be added twice: doing so asked the desk for `/api/desk/api/desk/state`, which
  // it answered honestly with a 404.
  const target = `/${path.filter(Boolean).join('/')}`
  const body = req.method === 'GET' || req.method === 'HEAD' ? undefined : await req.arrayBuffer()
  const result = await forward(req, target, body)
  const headers = new Headers()
  // Only what a browser needs. The desk's CSP and `X-Frame-Options` describe the desk's own page,
  // and forwarding them here would forbid this app's own styles and frames. `set-cookie` is not in
  // that category — it is the session, and dropping it is what makes every later call anonymous.
  const contentType = result.headers.get('content-type')
  if (contentType) headers.set('content-type', contentType)
  for (const cookie of result.headers.getSetCookie()) headers.append('set-cookie', cookie)
  headers.set('cache-control', 'no-store')
  return new Response(result.body, { status: result.status, headers })
}

export const GET = handle
export const POST = handle
export const DELETE = handle
export const PATCH = handle
export const PUT = handle
