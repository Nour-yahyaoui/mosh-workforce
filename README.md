# Mosh harness workforce

**An AI agent you can actually work with — chat, code, edit files, review, search and remember — built for Tunisians.**

Mosh replies in Derja, Arabic, French and English (mixed in one sentence is fine), prices in
TND, and can run **in the cloud** or **entirely on your machine** with a local model.

> **Status: mid-rebuild.** This repository is being restructured into the product described
> above. What runs today is a working chat brain plus a local workspace; the agent loop,
> tools and memory arrive in phases 5–7. Everything this README says below is true of the
> code in this branch — if you find a claim that is not, that is a bug.
>
> **CI is currently unable to start.** The account's Actions billing is blocked, so nothing is
> compiled and this branch has no automated verification. See [docs/CI-RUNNING.md](docs/CI-RUNNING.md).

---

## What runs today

Two Rust binaries that share one Cargo workspace:

| Binaries | What it does |
|---|---|
| `mosh-brain` (`crates/mosh-server`) | Streaming chat over SSE with model-first routing and multi-key failover, conversation storage, orchestration planning (`/api/orchestrate/plan`), account mode with GitHub sign-in, ~30 text/data tools, a WhatsApp webhook, and the Arena Wall queue. |
| `mosh-desk` (`apps/desk`) | The local workspace: the whole UI is compiled into the binary (no Node, no CDN), plus chats, uploaded skills, local memory, the `/agents` gateway, per-account project folders, conversational Neon SQL review, and the Wall client. |

`mosh-desk` is a real server, not a UI library: it owns its routes and can run on its own
against a remote brain, or alongside a local one.

## Run it locally

Requires stable Rust (1.79+). No Node.js is needed for either binary.

```bash
# Terminal 1 — the brain on :8080
make server          # cargo run -p mosh-brain

# Terminal 2 — the workspace on :3000, pointed at that brain
MOSH_BRAIN_URL=http://127.0.0.1:8080 make desk   # cargo run -p mosh-desk
```

Open <http://localhost:3000>. To run against a hosted brain instead, set
`MOSH_BRAIN_URL` to it; there is no implicit default.

**Accounts:** both services default to GitHub-only sign-in and require PostgreSQL
(`DATABASE_URL`). The OAuth App, the exact desk callback allowlist and the unsafe
offline-development switch are documented in [AUTH.md](AUTH.md). Missing configuration
stops the brain rather than silently exposing anonymous shared data.

Copy [`.env.example`](.env.example) and fill in placeholders locally — never commit a
filled-in `.env`.

## Layout

```
Cargo.toml            one workspace; shared dependency versions
crates/
  mosh-server/        mosh-brain — the Actix API (routes, SSE, accounts, tools)
  mosh-types/         shared types and typed errors
  mosh-security/      origin allow-list, CSP, rate limit, runtime profile   (built)
  mosh-security-actix/  the one request boundary both servers mount          (built)
  mosh-i18n/          ar / fr / en / Derja catalogue, TND money             (built)
  mosh-quota/         metering, daily limits, plans                         (built, free tier)
  mosh-sandbox/       the path jail everything else writes through          (built)
  mosh-llm/           provider trait, adapters, router, keys                (skeleton)
  mosh-agent/         the agent loop and approvals                          (skeleton)
  mosh-tools/         fs, shell, git, review, search, MCP                   (skeleton)
  mosh-memory/        summaries, long-term facts, retrieval                 (skeleton)
  mosh-store/         Store trait: Postgres + SQLite                        (skeleton)
  mosh-billing/       Konnect / Flouci, kept switched off                   (skeleton)
apps/
  desk/               mosh-desk — local workspace, embedded UI, /agents gateway
web/                  marketing site (Vue/Vite)
registry/             agent manifests
docs/                 ARCHITECTURE, DECISIONS, PROGRESS, PROVIDERS, QUOTA,
                      QUESTIONS, SESSIONS
```

Crates marked **skeleton** are doc comments with no logic yet, and they exist so imports and CI
cover them from the start. A crate is marked **built** only when it has behaviour and tests.
There is no `evals/` and no `deploy/` directory yet: the container build lives in `Dockerfile`
at the root, and the eval harness is Phase 11.

## Development

### Model tiers

Two roles, two providers: planning runs on **Groq** (`GROQ_API_KEY_1`), heavy work — code,
diffs, refactors — runs on **Arena** (`ARENA_API_KEY_1`). Coding falls back to thinking when
no Arena key is set; planning never falls back to the expensive tier. Verify a key without
spending anything with `POST /api/providers/test`, or see **Settings → Model tiers**.
Details and the cost rules: [`docs/PROVIDERS.md`](docs/PROVIDERS.md).

### The interface

The workspace UI is real source, not a string inside Rust: `apps/desk/src/ui/index.html`,
`ui/app.js` and `ui/style.css` (the brain's own page uses `crates/mosh-server/src/ui/`).
Each is embedded at compile time with `include_str!`, so there is still no Node, no CDN and
no build step — but editing the interface means editing an HTML, CSS or JS file, and the
build fingerprint changes when any of them does.

```bash
cargo test --workspace          # unit tests for both binaries and every library
cargo clippy --workspace --all-targets -- -D warnings
./scripts/check-paths.sh        # embedded assets + test-harness roots resolve
cargo run -p mosh-desk -- --version
```

CI (`.github/workflows/ci.yml`) runs, in order: formatting of new code, secret scan,
license/advisory audit, the per-file size limits, the path guard, the browser
accessibility suite, clippy over every workspace member, workspace tests, both release
builds, account-isolation and end-to-end smoke tests against real Postgres, and the Neon,
Wall, Groq-failover and long-response regressions.

The older `build.md` and the previous top-level README described a 13-directory
architecture (`core/`, `runtime/`, `protocols/`, `cloud/`) that never existed. That file is
replaced by `docs/ARCHITECTURE.md`, which separates what is built from what is planned.

## Licence

MIT — see the package metadata in each `Cargo.toml`.
