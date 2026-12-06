# MOSH Console

A local control interface for the **Mosh server**. Run it on your machine, point it
at a server URL, and drive the chat, agents, tools and files from a clean dashboard.

It is intentionally separate from the server's embedded UI (`server/src/ui.rs`) and
from the marketing site (`web/`). The console is your local operator surface.

## Quick start

```bash
cd console
npm install
npm run dev
```

Then open the printed local URL (default **http://localhost:5173**) and set the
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
| **Chat**   | Streaming word-by-word chat with the Mosh leader brain (SSE). Optimized to stay smooth on long replies. |
| **Agents** | Inspect support/research status, test the WhatsApp support agent, run research reports, and drive any agent in the full workforce roster. |
| **Tools**  | List the Mosh tool ecosystem, run any tool with JSON arguments, and view its result. |
| **Files**  | List server files, stream text files with syntax highlighting, and download binary files. |
| **Activity** | A full log of **who did what when** — every action is recorded with a timestamp, the actor, the action, the target and a summary. Filterable. |
| **Settings** | Set the server URL, the display user, and (later) the auth token. |

## Auth (coming soon)

Auth is not wired in yet, but the architecture is ready for it:

- **`src/store.js`** holds a persisted `token` and `user`. The `user` field is what
  is recorded on every activity entry (defaults to `local`).
- **`src/api.js`** is the single client every call goes through. It attaches the token
  as an `Authorization` header automatically when one is set, and records an activity
  entry for every mutating request.

When auth lands, the change is: populate `store.token` from the login response and set
`store.user` from the authenticated session. The activity log, the API client and the
**Activity** tab all keep working unchanged — they'll simply record the real user instead
of `local`.

## Project layout

```
console/
  index.html
  vite.config.js
  src/
    main.js          # app entry
    store.js         # reactive, persisted state + activity log (the "who did what when" core)
    api.js           # central API client: base URL, auth header, activity recording, SSE chat
    style.css        # shared solid (non-glassmorphism) theme
    App.vue          # shell: sidebar nav, connection status, view switching
    components/
      SettingsView.vue
      ChatView.vue
      AgentsView.vue
      ToolsView.vue
      FilesView.vue
      ActivityView.vue
```

## Build for production

```bash
npm run build      # outputs to console/dist
npm run preview    # serve the production build locally
```
