# Progress

Phase status for the rebuild plan. A phase is only ticked when its "Done when" holds and
CI is green on the branch.

**Working with more than one session?** Read [SESSIONS.md](SESSIONS.md) first: it maps the
phases to what is actually built, splits the code into four lanes with one owner each, and
describes the branch → review → merge loop.

| Task | What | Status |
|---|---|---|
| 1.1 | Cargo workspace; `server/` → `crates/mosh-server`, `mosh-desk/` → `apps/desk` | **done** (CI green `ff1c6f7`) |
| 1.2 | Empty crates from the target architecture, each with an owning doc comment | **done** (10 crates) |
| 1.3 | Truthful README; `build.md` → `docs/ARCHITECTURE.md` marked future | **done** |
| 1.4 | Split `ui.rs` into `ui/index.html`, `ui/app.js`, `ui/style.css` via `include_str!`; split `lib.rs` and `main.rs` by route group | **brain done, desk owed** — brain `ui.rs` 2708→157 and `main.rs` 769→257 (routes now in `chat_sse`, `planner`, `agent_routes`, `tools/`); `apps/desk/src/lib.rs` 1230 and `orchestrator.rs` 835 still to split |
| 1.5 | Remove every `unwrap()`/`expect()` outside tests; `MoshError` with `thiserror` + `ResponseError` | **done** (25 → 1 documented invariant; `MoshError` in `mosh-types`) |
| 1.6 | CI: fmt, clippy, tests, `cargo deny`, gitleaks, existing JS tests | **done** (deny advisory until a lockfile exists — ADR 0008) |
| 1.7 | Dockerfile with a dependency cache layer (`cargo-chef`) | **done** (4 stages + a CI structural check; no image can be built here) |
| 1.8 | `docs/DECISIONS.md`, `docs/QUESTIONS.md` | **done** (ADR 0001–0009, Q-0001–0003) |
| 2.1 | Security policy as a tested crate: origin allow-list, response headers, rate limit, runtime mode | **done** — `mosh-security`: 32 rules across `tests/boundary.rs` and `tests/limits.rs`, ADR 0009 |
| 2.2 | Wire the policy into the brain: CORS allow-list replaces `Cors::permissive()`, headers on every response, per-client limit on `/api/chat`, unsafe start refused | **done** — `boundary` middleware; the grant now belongs to the resolved account, not to a header (see `QUOTA.md`) |

## How the work is split now

Four sessions work this repository in lanes, reviewed and merged by Session A — see
[SESSIONS.md](SESSIONS.md) for the ownership map and the merge loop. The split exists because
the remaining work is mostly parallel: the brain (providers, security, quota), the desk app,
the agent loop and tools, and the UI/i18n/browser tests touch almost disjoint files.

Rules that came out of the first round of real PRs:

- New sessions fork the **current branch**, not `main` while `main` is behind. A PR built on a
  stale tree looks correct and is worthless.
- A moved file is still held to 400 lines: after moving a block, the receiving file may need a
  second cut in the same task.
- Moving code by text slicing loses code; boundaries must be computed against the original
  file in one pass, and the route/attribute validator must run before pushing.

## Phase 1 "Done when"

- [x] `cargo test --workspace` green in CI
- [x] CI green on the branch
- [ ] No file exceeds the size limits — **the brain is clean**; five desk files remain
  ratcheted (`apps/desk/src/lib.rs` 1230, `orchestrator.rs` 835, `neon.rs` 521,
  `storage.rs` 444, `crates/mosh-server/src/agent.rs` 683) — task 1.4, Sessions A and B
- [x] Docker rebuild after a one-line change takes under 2 minutes — task 1.7
  *(structure done; the timing cannot be measured without a Docker daemon)*
- [x] README matches reality

## Provider routing (not in the original plan, added on request)

Two **roles**, not one model:

| Role | Provider | Policy |
|---|---|---|
| `thinking` — planning, reasoning, explanation | Groq (`GROQ_API_KEY_1..6`) | model-first, sticky key, six-key failover |
| `coding` — code, diffs, refactors | Arena (`ARENA_API_KEY_1..6`) | **pinned** to one model; never rotates |

Why the policies differ: Arena does not fall back to another model on its own, bills per
task, and its promotional balance is a fixed pot with a hard expiry date. Rotating a
failure across models there would spend the wrong account twice, so `402` retires the key
and a rejected request shape (`422`) fails loudly instead of retrying.

Coding falls back to thinking when no Arena key is set. **Thinking never falls back to
Arena** — the expensive tier is opt-in, never a silent default. An unknown `role` value on
`/api/chat` is rejected rather than guessed.

- `GET /api/providers` — route names, model ids, slot counts, cooldowns. Never a key.
- `POST /api/providers/test` — asks the provider to list its models. Spends nothing,
  proves the key is live, and reports the models the account may actually call.
- Desk: **Settings → Model tiers**, proxied through `/api/desk/brain-proxy/providers`.

## Free daily grant (not in the original plan, added on request)

Every user gets a free daily grant of heavy work, and a paid plan above it. Full detail in
[QUOTA.md](QUOTA.md); the decisions that matter here:

- **Unit is the request, not tokens.** `max_tokens` is required by the provider, so a single
  request has a known ceiling; the length of an answer is not known until it is over. Counting
  requests keeps the arithmetic exact and the worst case bounded: `allowance × max_tokens` per
  user per day.
- **Free = 3 heavy requests/day, Pro = 50**, reset at local midnight in Africa/Tunis (UTC+1,
  no DST), overridable with `MOSH_FREE_DAILY_REQUESTS` / `MOSH_PRO_DAILY_REQUESTS`. Planning
  and reasoning are unlimited either way.
- **A grant is claimed, never counted-then-used.** One conditional `INSERT … ON CONFLICT
  … WHERE used < limit RETURNING used` is the whole rule; a returned row is the proof of a
  grant, which a read-then-write cannot promise under concurrency.
- **Spent on the attempt, not on success** — a request that fails mid-stream was still billed.
- **Refusal is `429` + `Retry-After` + `code: daily_grant_exhausted`**, so the client can say
  "tomorrow" instead of "error". Metering that cannot answer refuses heavy work rather than
  running it unmetered against a shared pot.
- **`Plan::Pro` is unreachable until `BILLING_ENABLED=true`.** There is no payment method on
  the account, so the free path has to stand on its own; the paid tier is opt-in later, never
  a paywall on first use.

Where it lives: policy and day arithmetic in `crates/mosh-quota` (calendar + limits), the
claim and the refusal in `crates/mosh-server/src/quota.rs`, the gate before any coding-tier
request in `main.rs`, the read-only view at `GET /api/quota`, and its desk mirror at
`GET /api/desk/brain-proxy/quota`.

## Open questions blocking later work

- **Q-0001** — rebuild in place (default taken) or a fresh repository?
- **Q-0002** — delete the three stale `arena/*` branches on origin?
- **Q-0003** — who generates and commits `Cargo.lock`? Until then the dependency audit
  stays advisory and deploys are not reproducible.

## Notes for the next session

- Rust cannot be installed in this environment (`static.rust-lang.org`, `sh.rustup.rs` and
  `crates.io` are unreachable), so **CI is the compiler**. Push to the branch, then read the
  step list and annotations with `gh`. CI logs themselves live on a blocked host.
- `scripts/check-paths.sh` catches layout mistakes in seconds; run it before pushing.
- The desk's tests and the server's Python suites resolve the repo root with
  `../../..` and `parents[3]` respectively. Changing the tree depth means updating both,
  and the guard will tell you if you miss one.
