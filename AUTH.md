# GitHub accounts: brain + mosh-desk

Mosh now uses **Continue with GitHub** for both registration and returning sign-in.
There are no passwords, email forms, or global user tokens. The stable identity
is GitHub's numeric user ID, not a changeable username or email address. First
successful authorization creates a database account; later sign-ins reuse it.

## Required deployment configuration

Create a **GitHub OAuth App** in your GitHub developer settings. Set its callback
URL to the brain's public URL plus `/auth/github/callback`.

Brain environment (set secrets in your deployment's secret settings, not Git):

```sh
DATABASE_URL=postgresql://...                 # working PostgreSQL required
GITHUB_CLIENT_ID=...                         # OAuth App client ID
GITHUB_CLIENT_SECRET=...                     # secret: server only
GITHUB_REDIRECT_URI=https://brain.example/auth/github/callback
MOSH_DESK_CALLBACK_URLS=https://desk.example/auth/callback
```

`MOSH_DESK_CALLBACK_URLS` is a comma-separated **exact** callback allowlist. There
is no wildcard, inferred Host header, or user-controlled redirect target. Brain and
desk use the same GitHub OAuth App: the callback always lands on the brain first.

**The default local setup needs no entry at all.** The addresses that ship with
the binary are already accepted:

| Address | What it is |
| --- | --- |
| `https://mosh-workforce.onrender.com/auth/callback` | the hosted desk |
| `http://localhost:3000/auth/callback` | `make desk` |
| `http://127.0.0.1:3000/auth/callback` | the same desk, other spelling |
| `http://localhost:3200/signin/callback` | `make workspace` (the surface you actually use) |
| `http://127.0.0.1:3200/signin/callback` | the same workspace, other spelling |

Set the variable only for an address this build cannot know: a desk or workspace on
a hostname, port or preview domain of your own. Then list **each** address you use,
exactly.

**Both loopback spellings are listed above for a reason.** `localhost` and
`127.0.0.1` are different addresses to a browser, and a sign-in that starts on one
and finishes on the other fails at the last step with "this browser did not send
the sign-in cookie". If you add a loopback address of your own, add both spellings.

The desk advertises itself as `http://localhost:<port>` on a loopback bind and
uses that same origin for the cookie, so starting from `localhost` is the path
that always works. `MOSH_DESK_PUBLIC_URL` overrides it when the desk sits behind
a proxy.

Desk environment:

```sh
MOSH_BRAIN_URL=https://brain.example
MOSH_DESK_PUBLIC_URL=http://localhost:3000
# For a hosted desk: MOSH_DESK_PUBLIC_URL=https://desk.example
```

URLs require HTTPS except HTTP loopback (`localhost`/`127.0.0.1`). Use the exact
browser-visible desk origin; preview domains must be explicitly configured and
allowlisted. Do not point a real login at a temporary/untrusted preview domain.
The brain URL and account identity cannot be changed from authenticated desk
settings. The OAuth client secret is **never** needed by mosh-desk or the browser.

Start the brain normally, then `make desk`. A signed-out browser sees only the
GitHub sign-in screen. The same button registers or signs in. Successful login
opens the private workspace. A GitHub identity / **Sign out** control is visible
while signed in. No live GitHub OAuth App has been configured or deployed by this
change; deployment credentials and URLs must be supplied by the operator.

Run a single brain/desk replica, or use sticky routing for the in-memory OAuth
flows and desk browser sessions. This implementation does not offer distributed
login-state replication.

Account mode is the default. Missing OAuth configuration or a missing/unavailable
account database stops the brain instead of exposing anonymous shared data. Use
`/api/health` for brain deployment health checks, not authenticated `/api/status`.

## Desk-to-brain authentication

1. The desk creates an expiring browser-bound login nonce, a state value, and a
   high-entropy verifier in server memory. It redirects to the brain with the
   verifier's SHA-256 challenge and an allowlisted callback.
2. The brain creates its own random state and HttpOnly browser-binding cookie,
   and redirects to GitHub. GitHub is contacted only by the browser and brain.
   No repository or email scopes are requested.
3. The brain consumes state once, verifies the binding cookie, exchanges the
   GitHub code server-side, and reads `/user` from GitHub. GitHub's access token
   is used only for identity lookup and is not persisted.
4. A 60-second, single-use handoff code returns to the desk. It is **not** an API
   token. The desk checks its browser state and exchanges code + verifier via a
   server-side request. Redirects are disabled on auth HTTP clients.
5. The brain issues a random application bearer session (seven days) and stores
   only its SHA-256 digest in PostgreSQL. The desk holds that bearer in process
   memory and sets a separate random HttpOnly, SameSite=Lax browser cookie.
   Secure cookies are used for configured HTTPS deployments. No bearer is
   returned through desk state JSON, localStorage, browser cookies, or disk config.
6. Before serving private desk data, the desk verifies its session with the
   brain. Revoked/expired sessions cannot read local account data. Brain outages
   deny private access rather than falling back to the old global workspace.

OAuth state lasts ten minutes, handoffs one minute, application sessions seven
days. Brain/desk restarts invalidate pending login handoffs. Desk restart requires
sign-in again because bearer sessions are not saved locally; account data remains.
A new login for the same account on the same desk replaces its previous local
browser session. Different accounts may be signed in concurrently in different
browser profiles. Multiple tabs with the same cookie share the same account.

Sign out clears the local cookie and in-memory session and attempts to revoke
its brain bearer. If the brain is unreachable, local sign-out still completes;
the unreachable brain token expires normally. Signing out does not erase saved
chats/files or forget separately saved OS-keyring Neon connections. Idle Neon
capabilities are revoked on desk sign-out; already-authorized SQL transactions
are not cancelled or falsely reported as rolled back.

## Isolation and existing data

- Brain sessions carry an account namespace; all list/read/write/delete methods
  enforce it, including agent output saves and supplied chat session IDs.
- Brain files and support/research state are account-scoped. Upstream Groq keys
  and quota routing remain operator infrastructure, not per-user credentials.
- Desk chats, skills, memory, workspaces, installed agents, usage, Neon grants and
  Wall state live beneath `.mosh-desk/accounts/<account UUID>/` (or the configured
  data directory). Browser requests cannot choose their account ID.
- The pre-account shared desk state and brain sessions/files are **not** silently
  assigned to the first person who signs in. They stay untouched and invisible
  in account mode. Back up before any deliberate offline data migration.
- Legacy global Wall owner-key routes and WhatsApp webhook integrations are
  disabled in account mode rather than exposing shared integration authority.
  Their standalone developer-mode tests still run. Account-aware pairing/webhook
  ownership is separate work; do not enable anonymous mode to expose them online.

This is isolation between remote account users, not protection from a hostile
machine administrator, filesystem access, browser extensions, same-origin XSS,
or another process acting as the logged-in OS user. Keep the desk origin and
host trusted, protect the data directory, and terminate HTTPS correctly. A request
already authorized and in progress may finish after sign-out/revocation.

## Development and verification

`MOSH_AUTH_DISABLED=1` explicitly enables the **old unsafe shared development
mode**, for offline UI/provider tests only. Never use it in a public deployment — and as of
phase 2 you cannot: a process whose `BIND` is anything other than loopback refuses to start
with this set (`mosh-security`, ADR 0009). CI runs the integration suite this way on
`127.0.0.1` deliberately.
Both processes must opt out when running the old anonymous local test setup.
CI labels this bypass explicitly and separately launches real account-enabled
processes for the authentication integration suite.

```sh
# After building both release binaries and installing psycopg[binary]:
DATABASE_URL=postgresql://test-user:test-pass@127.0.0.1:5432/test-db \
  python3 crates/mosh-server/tests/accounts.py
```

The suite uses real Rust services + disposable PostgreSQL + an offline GitHub
shaped provider. It checks login/registration/account reuse, private desk storage,
brain credential forwarding, unauthenticated denial, cross-account chat denial,
origin checks, logout and no bearer persistence. The mock provider is activated
only by `MOSH_AUTH_TEST_PROVIDER=1` with `MOSH_AUTH_TEST_GITHUB_URL` restricted to
loopback; never set these in a real deployment. Ordinary OAuth always uses
`github.com` and `api.github.com`. No live GitHub credentials are used in tests.

## Online workspace (brain and desk parity)

The brain's signed-in `/` now serves the same embedded workspace and mounts the
same Rust chat/agent/skill/file/tool/SQL routes as mosh-desk. It does **not** start
a second web service. Browser requests stay same-origin; the server forwards
brain API calls internally with the authenticated session. Keep the existing
GitHub callback URL; no extra OAuth app or client-side credentials are needed.
Legacy account-unsafe Wall/WhatsApp integrations remain disabled.

- Hosted chats, skills, memory, agents and artifacts live under
  `MOSH_WORKSPACE_DATA_DIR/accounts/<account-id>/`. The default is
  `$FILES_DIR/.workspace`; existing standalone desk data is not moved or shared.
- Configure `MOSH_WORKSPACE_DATA_DIR` on a **persistent writable disk**, plus a
  persistent `FILES_DIR` for brain output. Neon/Postgres account and session
  persistence does not persist these filesystem workspaces. An ephemeral/free
  host loses workspace files on redeploy. Back up the disk and keep permissions
  private to the service user.
- Set `MOSH_REGISTRY_DIR` to the repository's `registry` folder for native/source
  deployments if the checkout moves after compilation. The Docker image copies
  it to `/app/registry` and sets the variable. Native builds require the whole
  repository: `server` now depends on the sibling `apps/desk` Rust library.
  For Render, leave **Root Directory** at the repository root, build with
  `cargo build --manifest-path crates/mosh-server/Cargo.toml --release`, and start
  `./server/target/release/mosh-brain` (`server/render.yaml` matches this).
- Run a single replica (or sticky routing with shared durable disk). Streams,
  database approval grants, cancellation, account caches and live database
  connections are process-local. This does not add multi-replica synchronization.
- Online agent downloads still require explicit permission and install only into
  that account's hosted `/agents` directory, never the laptop's agents folder.
- SQL approvals and private connection entry use the same guards as desk.
  Desktop OS keyring saving is deliberately unavailable online (UI **and** API);
  connect without saving. Connections/grants are in memory and are revoked at
  logout or lost on restart. Previously authorized in-flight work may finish.

Enter sends immediately: the input clears, a pending user turn and thinking state
appear before chat creation/planning returns. Server acknowledgement replaces the
pending turn; unconfirmed delivery stays visible and restores the draft for manual
recovery (no automatic retry that could duplicate a request). Pending content is
not persisted in browser storage. Shift+Enter still inserts a newline.

The new-content prompt only appears when content arrives below your reading
position. Dismiss it for the current turn with **×**, disable it with **Don't show
again**, or toggle it back in **Settings → Reading & notifications**. The choice is
saved on that browser; manual **Jump to latest** and real work/error status remain
available regardless of the prompt setting.
