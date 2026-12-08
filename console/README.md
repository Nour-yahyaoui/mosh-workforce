> **Legacy prototype:** The console is now **[mosh-desk](../apps/desk/README.md)**, implemented and served in Rust. Run `make desk` from the repository root for the current monochrome workspace. This directory is retained for reference; it is not the active console and does not need to be built.

# MOSH Console

A local control interface for the **Mosh server**. Run it on your machine, point it
at a server URL, and drive the chat, agents, tools and files from a clean dashboard.

Built with **Next.js (App Router) + React + TypeScript**. It is intentionally separate
from the server's embedded UI (`crates/mosh-server/src/ui.rs`) and from the marketing site
(`web/`). The console is your local operator surface.

## Quick start

```bash
cd console
npm install
npm run dev
```

Then open the printed local URL (default **http://localhost:3000**). The console
defaults to the public Mosh instance at **`https://mosh-workforce.onrender.com`** —
the connection pill turns green as soon as it responds. You can change the **Server
URL** in **Settings** to point at a locally-run server (e.g. `http://localhost:8080`)
when you have one up.

The server uses permissive CORS, so the console can call it directly from any origin —
no proxy or rebuild needed when you change the URL.

## What it does

| Tab        | Capability |
|------------|------------|
| **Chat**   | Streaming word-by-word chat with the Mosh leader brain (SSE). **Ask Mosh to build an agent or tool** (or use the **Agent / Tool** buttons) — Mosh always **asks first**, then walks you through Think → Download → Integrate → Verify live, showing every step. Plain questions stream a normal reply. |
| **Agents** | Inspect support/research status, test the WhatsApp support agent, run research reports, and drive any agent in the full workforce roster. |
| **Tools**  | List the Mosh tool ecosystem, run any tool with JSON arguments, and view its result. |
| **Files**  | List server files, view text files with syntax highlighting, and download binary files. |
| **Activity** | A full log of **who did what when** — every action is recorded with a timestamp, the actor, the action, the target and a summary. Filterable. |
| **Usage**  | **Your usage** — chats, words, integrations proposed/approved/cancelled, pipeline steps, and the local demo rosters of integrated agents and tools, plus every scenario test. Persists across refreshes. |
| **Settings** | Set the server URL, the display user, and (later) the auth token. |

### The ask-first build flow

When you ask Mosh to integrate/build/add an **agent** or **tool**, Mosh never acts
silently:

1. **Proposal** — Mosh picks the right agent/tool for your scenario and asks *“Shall I
   download and integrate the X?”* with **Approve** / **Cancel**. Nothing happens
   until you approve.
2. **Pipeline** — on approval, Mosh runs a live, step-by-step pipeline, each stage
   streaming its reasoning into a log: **Think** → **Download** → **Integrate** →
   **Verify** → **Ready**, with a progress bar.
3. **Scenario test** — once **Ready**, the agent/tool is added to your local roster and
   you can run a scenario test to see it respond.

The build flow is a local, deterministic demo: it works fully offline, so you can test
agent-building from a scenario even before the sub-agents are wired up on the server.

## Auth (coming soon)

Auth is not wired in yet, but the architecture is ready for it:

- **`src/lib/store.ts`** holds a persisted `token` and `user`. The `user` field is what
  is recorded on every activity entry (defaults to `local`).
- **`src/lib/api.ts`** is the single client every call goes through. It attaches the token
  as an `Authorization` header automatically when one is set, and records an activity
  entry for every mutating request.

When auth lands, the change is: populate `store.token` from the login response and set
`store.user` from the authenticated session. The activity log, the API client and the
**Activity** tab all keep working unchanged — they'll simply record the real user instead
of `local`.

## Project layout

```
console/
  next.config.ts       # allowedDevOrigins for preview hosts; no API proxy needed
  tsconfig.json        # strict TypeScript, "@/*" -> "./src/*"
  src/
    app/
      layout.tsx       # root layout + metadata
      page.tsx         # renders the console shell
      globals.css      # shared solid (non-glassmorphism) theme
      error.tsx        # last-resort error boundary
    lib/
      store.ts         # persisted state + activity log + usage counters (useSyncExternalStore)
      api.ts           # central API client: base URL, auth header, activity recording, SSE chat
      build.ts         # ask-first integration flow: catalogs, intent detection, pipeline stages
      types.ts         # response types for the Mosh server API
    components/
      ConsoleApp.tsx   # shell: sidebar nav, connection status, view switching
      icons.tsx        # inline SVG icons (no icon dependency)
      views/
        ChatView.tsx   # streaming chat + guided ask-first build flow
        AgentsView.tsx
        ToolsView.tsx
        FilesView.tsx
        ActivityView.tsx
        UsageView.tsx  # your usage + integrated demo rosters + scenario tests
        SettingsView.tsx
```

## Scripts

| Script | Description |
|--------|-------------|
| `npm run dev`   | Dev server on `0.0.0.0:3000` (Turbopack) |
| `npm run build` | Production build (static routes) |
| `npm start`     | Serve the production build on `0.0.0.0:3000` |
| `npm run lint`  | Typecheck (`tsc --noEmit`) |

The store is a small observable backed by `useSyncExternalStore`, and it only reads
`localStorage` after mount, so the route prerenders as static content without a
hydration mismatch.

## Notes

- Every page is a client surface: the console talks to a user-configured server URL
  straight from the browser, so there is no server-side proxy to configure.
- `next.config.ts` sets `allowedDevOrigins: ['*.e2b.app']` so the dev server accepts
  requests proxied through cloud preview hosts (plus any localhost port).
