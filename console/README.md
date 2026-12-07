# MOSH Console

A local control interface for the **Mosh server**. Run it on your machine, point it
at a server URL, and drive the chat, agents, tools and files from a clean dashboard.

Built with **Next.js (App Router) + React + TypeScript**. It is intentionally separate
from the server's embedded UI (`server/src/ui.rs`) and from the marketing site
(`web/`). The console is your local operator surface.

## Quick start

```bash
cd console
npm install
npm run dev
```

Then open the printed local URL (default **http://localhost:3000**) and set the
**Server URL** in **Settings** to where your Mosh server is running, e.g.:

```
http://localhost:8080
```

The connection pill in the top bar turns green when the server responds. The server
uses permissive CORS, so the console can call it directly from any origin — no proxy
or rebuild needed when you change the URL.

## What it does

| Tab        | Capability |
|------------|------------|
| **Chat**   | Streaming word-by-word chat with the Mosh leader brain (SSE). Words are batched per animation frame so long replies stay smooth. |
| **Agents** | Inspect support/research status, test the WhatsApp support agent, run research reports, and drive any agent in the full workforce roster. |
| **Tools**  | List the Mosh tool ecosystem, run any tool with JSON arguments, and view its result. |
| **Files**  | List server files, view text files with syntax highlighting, and download binary files. |
| **Activity** | A full log of **who did what when** — every action is recorded with a timestamp, the actor, the action, the target and a summary. Filterable. |
| **Settings** | Set the server URL, the display user, and (later) the auth token. |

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
      store.ts         # persisted state + activity log (useSyncExternalStore)
      api.ts           # central API client: base URL, auth header, activity recording, SSE chat
      types.ts         # response types for the Mosh server API
    components/
      ConsoleApp.tsx   # shell: sidebar nav, connection status, view switching
      icons.tsx        # inline SVG icons (no icon dependency)
      views/
        ChatView.tsx
        AgentsView.tsx
        ToolsView.tsx
        FilesView.tsx
        ActivityView.tsx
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
