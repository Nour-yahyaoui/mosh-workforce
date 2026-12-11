# The workspace — the desk's surface, in Next.js

`apps/workspace` is the surface for `mosh-desk`: conversations, the transcript, the workforce and
the produced pages. It replaces the hand-written HTML/JS page that used to be embedded in
`apps/desk/src/ui/`, which is retired rather than deleted (see *What happened to the old UI*).

```bash
# 1. the desk, which holds the state and talks to the brain
make desk                      # :3000

# 2. the workspace, in another terminal
make workspace-install         # once
make workspace                 # :3200, opens on http://localhost:3200
```

`MOSH_DESK_URL` points the workspace at another desk (default `http://127.0.0.1:3000`).

## Why it is a separate app, and what that costs

The desk refuses a write whose `Origin` is not its own — `apps/desk/src/auth.rs` — which is the rule
that stops a page on another origin from driving someone's workspace. So the browser cannot call
the desk from `:3200`. Every request therefore goes to this app's own `/desk/*`, which forwards
server-side:

```
browser ──/desk/api/desk/state──▶ workspace (route handler) ──▶ desk /api/desk/state
```

Three consequences, in order of how much they matter:

1. **It is not an open proxy.** The forwarded path must start with `/api/desk/` and cannot contain
   `..`, so `/auth/login`, `/agents` and the desk's own page are unreachable through it. This is
   checked by `apps/workspace/checks/` and by the allow-list itself (`src/lib/desk.ts`).
2. **The desk's token never reaches the browser.** It stays on the server, where the desk put it.
3. **The desk must be running.** There is no offline mode, by design: a surface that invents a
   conversation the desk does not have is a surface that lies.

## The preview, and why it is proxied too

A produced page is served by the desk at `/api/desk/preview/{chat}/{folder}/{file}`, with
`X-Frame-Options: SAMEORIGIN` and `frame-ancestors 'self'` — correct, because the page is
model-written code. A frame on `:3200` pointing at `:3000` is therefore refused by the browser, and
the person sees an empty box with no message. That was the reported "the agent doesn't run the
preview".

The workspace re-serves the same document from its own `/preview/{chat}/{folder}/{file}`, so the
page and this app share an origin and the frame loads. The page is still sandboxed
(`allow-scripts`, no `allow-same-origin`) and still bound by the preview CSP the desk defines.

## The identity

The logo is the one thing carried over unchanged: a hand-inked mask with gold leaf. The surface is
built from the three materials it is made of — warm paper, ink, and one gold accent.

| | |
|---|---|
| **Paper** | `#f6f1e7` — cream, never `#fff`, with a grain drawn inline |
| **Ink** | `#1b1712` — warm black, never `#000` |
| **Gold** | `#a9803a` — a signal, not a colour scheme: the active row, the primary action, a focused control |
| **Display** | the serif a person reads: `ui-serif`, Iowan, Palatino, Georgia |
| **Machinery** | `ui-sans-serif` for labels, `ui-monospace` for code and file names |

One type scale (nine steps), one spacing rhythm (4px), two radii plus a pill. Dark mode is made of
the same ink rather than an inverted theme, because gold reads on both.

The identity is deliberately *not* the monochrome one the old page used: a grey console with a
blue-teal accent is what every developer tool looks like, and the logo was already warmer and more
considered than the page it sat on.

## Layout

Three columns that behave like a desk: conversations on the left, the page being written in the
middle, the thing being looked at on the right. Everything that is not a conversation — skills,
agents, files, usage, the brain — is behind **Settings**, because those are places a person visits
and leaves.

## What happened to the old UI

`apps/desk/src/ui/` still exists and `mosh-desk` still serves it at `/`. It is kept for one reason:
it is the fallback when the workspace is not running, and it is what the Rust test suite asserts
against. It is no longer the surface anyone should use, and no new feature goes there.

The Rust `/api/desk/*` surface is unchanged: this app is a client of it, so the two can be
deployed and restarted independently.

## Checks

```bash
cd apps/workspace
npm run typecheck      # tsc --noEmit
npm run build          # also typechecks, and catches a component that reads a shape the desk
                       # does not send
node checks/mock-desk.cjs &                                  # a desk that speaks the real protocol
MOSH_DESK_URL=http://127.0.0.1:3399 npx next dev -p 3200 &
node checks/workspace.cjs                                    # the four reported bugs, asserted
```

The mock desk is a fixture, not a second implementation: nothing in it touches a model, and the page
it returns is fixed so a screenshot can be compared between runs.
