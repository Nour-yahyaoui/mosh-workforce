# Architecture

Two things live in this file on purpose: **what is built** and **what is planned**. They
are never mixed in the same section, because the previous documentation described crates
that did not exist and that cost trust.

## 1. What is built

```
Browser ──► mosh-desk (apps/desk, :3000) ──► mosh-brain (crates/mosh-server, :8080) ──► provider
             │   embedded UI (include_str!)        │   SSE streaming chat
             │   chats, skills, local memory       │   orchestration planning
             │   /agents gateway                   │   accounts (GitHub OAuth, Postgres)
             │   project folders (per account)     │   ~30 text/data tools
             │   Wall client                       │   WhatsApp webhook, Wall queue
```

- **One workspace, two binaries.** `Cargo.toml` at the root pins shared dependency
  versions; `crates/mosh-server` and `apps/desk` are members.
- **The desk is a server.** It renders its UI from files embedded at compile time
  (`apps/desk/src/ui.rs` + `vendor/`, `neon_ui.js`, `wall_ui.js`) and serves its own routes,
  including an auth gate and dashboard data.
- **The desk never holds a provider key.** It forwards to the brain, which owns the keys
  and the key pool.
- **Agent execution is permission-gated.** A run asks the brain for a plan, checks
  `registry/agents/<id>/manifest.json` locally, asks the user before downloading a missing
  agent from GitHub, then runs agents sequentially through the single `POST /agents`
  gateway where memory and skills are attached.
- **Accounts isolate data.** Chats, memory, files, project folders and local agents are
  per account; the hosted brain denies project-folder access through its API.

## 2. What is planned (and not built yet)

Each item below is tracked by a phase in the rebuild plan and by an empty crate in
`crates/`. None of them is implemented in this branch.

| Planned | Crate | Phase |
|---|---|---|
| Provider trait, Ollama + OpenAI-compatible adapters, fast/strong router | `mosh-llm` | 3 |
| Local mode: SQLite, in-process brain, first-run wizard | `mosh-store`, `apps/desk` | 4 |
| Agent loop: plan → tool → observe → verify, approvals, diff previews | `mosh-agent` | 5 |
| Tools: fs, shell, git, review, test, web search/fetch, MCP client | `mosh-tools` | 6 |
| Sandbox: path jail, command runner, resource limits | `mosh-sandbox` | 6 |
| Memory: summaries, typed long-term facts, retrieval, privacy detector | `mosh-memory` | 7 |
| Plans, metering, daily counters in millimes | `mosh-quota` | 8 |
| Billing: Konnect, Flouci, webhooks, invoices (switched off) | `mosh-billing` | 9 |
| ar / fr / en / Derja catalogue and Tunisian formatting | `mosh-i18n` | 10 |
| Evals: coding, review, search, Derja, safety, tools | `evals/` | 11 |

### Ideas carried over from the old `build.md`, kept as future notes

The deleted `build.md` proposed a much larger tree. These are the parts worth keeping as
intent, not commitments:

- **Protocols before features.** If agents, tools and the event bus are to be independent,
  their message/task/event contracts belong in one place before three subsystems grow
  their own shapes. Candidate home: `crates/mosh-types` plus a `protocols` module.
- **A registry of everything.** Agents today use `registry/agents/<id>/manifest.json`; the
  same pattern (versioned, testable folders) extends to skills, prompts and tools.
- **Factories as a north star.** "Build a new agent when none exists" is the product
  differentiator. It depends on the agent loop (phase 5) and tools (phase 6) being solid,
  so it stays later than they do.
- **Observability from the start.** Request IDs and structured logs are cheap now and
  expensive to retrofit; phase 11 formalises them.

## 3. Non-negotiables

From the rebuild plan, applied in this repository:

1. One task = one small commit, `phase-X.Y: what changed`.
2. Tests first for logic (quota, routing, path jail, billing); a task is done when CI is green.
3. No secrets in git; `.env.example` holds placeholders; CI scans every push.
4. Never break an earlier phase; the full suite runs before every commit.
5. No giant files: 400 lines Rust, 300 lines TS/Vue. Two legacy files are grandfathered
   until task 1.4 splits them, and CI enforces the limit for everything else.
6. No `unwrap()`/`expect()` outside tests — typed errors instead.
7. Ask before destructive actions; log the question in `docs/QUESTIONS.md`.
8. Docs stay true; fix them in the same commit as the code.
9. Every user-visible string goes through `mosh-i18n` once it exists.
10. Verify prices, payment APIs and legal rules against the official source and record the
    date checked in `docs/DECISIONS.md`.
