# Security

What Mosh protects, what it does not, and where each decision lives in code. Written to be read
by someone deciding whether to run this on their own machine, and by the next person who has to
change it.

## The shape of the thing

Mosh Desk is one process on one machine. It renders a page, keeps a workspace on disk, and talks
to a brain (`mosh-brain`) that holds the provider keys. The page never holds a provider key. The
desk holds a bridge token that lets it talk to the brain as you.

```
browser ──same-origin──► mosh-desk (Rust)  ──bearer──► mosh-brain (provider keys live here)
                             │
                             └─ .mosh-desk/ on disk: state, workspaces, skills, audit.log
```

Everything below is about the arrows and the disk.

## What is protected, and how

**Cross-site requests.** Two independent checks, deliberately not merged:

- `boundary.rs` configures the shared CORS boundary (`mosh-security-actix`): one allow-list, the
  desk's own origin, a rate limit on the routes that spend money, and no wildcard.
- `auth.rs::write_allowed` refuses any non-`GET` request whose `Origin` is not this desk, or that
  carries no origin and no `Sec-Fetch-Site: same-origin`. This is independent of CORS on purpose:
  CORS is a browser courtesy, and a request that never went through a browser gets no CORS
  preflight. A refusal here is written to the audit log.

There is no separate CSRF token because there is no ambient credential a cross-site page could
ride. Sessions are cookies with `HttpOnly`, `SameSite=Lax`, and `Secure` whenever the origin is
HTTPS. `Lax` already stops the cookie from travelling on a cross-site `POST`, and the origin
check stops the request even if it did. A token would add a third mechanism that changes nothing.

**Secrets on disk.** The bridge token is not in `state.json`. It lives in `.mosh-desk/token`,
mode `0600`, created with that mode before the first byte is written (`secret.rs`), and it is
never serialised into the state the browser can fetch. On Windows it is sealed with DPAPI for the
current user.

This is a locked drawer, not a vault. It stops the token appearing in a synced folder, a backup, a
screenshot of `state.json`, or an `/api/desk/state` response. It does **not** stop a process
running as you from reading it — nothing short of a separate user account would, and that is not
what this app is.

**The page never receives a token.** `/api/desk/state` clears `token` in every mode and reports
only `token_set: true|false`, so Settings can say "Saved — leave blank to keep" without holding
the secret. This used to differ between hosted and local; it no longer does.

**Workspace path traversal.** Every artifact filename goes through `artifacts::slug()` before it
touches the disk, and every read through `storage::sanitize_filename`. A model that answers with
`//../../etc/passwd` in a code fence gets a file called `passwd.html` inside its own chat folder.

**SQL.** The Neon agent does not let the model run statements. It proposes SQL, shows it, and
requires an approval bound to a hash of the exact statement and a one-time approval id
(`neon.rs::…approve`). A changed statement invalidates the approval.

**Rendered output.** Model-authored Markdown is rendered with `html: false`, and images are
replaced with their alt text, so a reply cannot make the browser fetch a third-party URL. A
produced page is previewed in an `<iframe sandbox="allow-scripts allow-forms allow-modals">` with
no `allow-same-origin`: the page runs, and cannot touch this app's DOM, storage or cookies.

**Headers.** `mosh-security` sets the profile in one place: CSP with a nonce and no `unsafe-eval`,
`frame-ancestors 'none'`, `Referrer-Policy: no-referrer`, and `no-store` on everything
authenticated.

**The audit log.** `.mosh-desk/audit.log`, one JSON line per event, append-only from the
application's side (`storage::audit`). It records `settings.save` (who pointed the desk at which
brain, and whether the token was replaced — never the token), and `chat.delete` (allowed or
refused), and every cross-origin write refused before a handler ran. It is not the activity feed:
clearing the activity list does not touch it, and it is never trimmed by the UI.

## What is not protected

Being explicit is the point of this section.

- **A local attacker running as your user** can read the workspace, the token file, and the audit
  log. The token file's mode stops other accounts, not yours.
- **The brain's provider keys** are the brain's problem, not the desk's. The desk never sees them.
- **A malicious page the model produced** runs in a sandboxed iframe with scripts allowed, because
  a preview that cannot run scripts cannot preview an app. It cannot reach the desk's origin.
- **Prompt injection from a skill file** is not solved. A skill is trusted input: it is sent to the
  model as instructions, and a skill that says "ignore the user" will be obeyed. Only attach
  skills you have read.
- **Denial of service from a local user** is rate-limited on the routes that spend money, not on
  reads. A loop of `GET /` will still cost you CPU.
- **No multi-user isolation on one desk.** Hosted mode scopes each GitHub account to its own
  workspace (`auth.rs::gate`); local mode is one person by definition.

## Reporting

Open an issue at `github.com/Nour-yahyaoui/mosh-workforce` with the steps to reproduce. Do not
include a token, a key, or the contents of `.mosh-desk/`. If the report involves a leak of
provider credit, rotate the key first.

## Where each decision lives

| Concern | File |
|---|---|
| CORS allow-list, rate limit, headers | `crates/mosh-security*`, configured by `apps/desk/src/boundary.rs` |
| Session cookie, origin gate, audit on refusal | `apps/desk/src/auth.rs` |
| Token at rest | `apps/desk/src/secret.rs` |
| Artifact naming and path safety | `apps/desk/src/artifacts.rs`, `storage::sanitize_filename` |
| SQL approval | `apps/desk/src/neon.rs` |
| Preview sandbox | `apps/desk/src/ui/index.html`, `ui/output.js` |
| Audit log | `apps/desk/src/storage.rs` (`audit`, `Outcome`) |
