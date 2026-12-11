# Progress

Phase status for the rebuild plan. A phase is only ticked when its "Done when" holds and
CI is green on the branch.

**Rows 5.1, 5.2, 3, 4 and 6 below are marked done with CI unable to run.** Their checks were done
locally where possible — the browser suite is green including a new diagram regression — but GitHub
refused to start the jobs for these commits with a billing error, so rustfmt, clippy and the Rust
tests have not been run against them. They stay marked done only until that is verified; if the
jobs come back red, the row is wrong and gets corrected with the fix.

**Working with more than one session?** Read [SESSIONS.md](SESSIONS.md) first: it maps the
phases to what is actually built, splits the code into four lanes with one owner each, and
describes the branch → review → merge loop.

| Task | What | Status |
|---|---|---|
| 1.1 | Cargo workspace; `server/` → `crates/mosh-server`, `mosh-desk/` → `apps/desk` | **done** (CI green `ff1c6f7`) |
| 1.2 | Empty crates from the target architecture, each with an owning doc comment | **done** (10 crates) |
| 1.3 | Truthful README; `build.md` → `docs/ARCHITECTURE.md` marked future | **done** |
| 1.4 | Split `ui.rs` into `ui/index.html`, `ui/app.js`, `ui/style.css` via `include_str!`; split `lib.rs` and `main.rs` by route group | **done** — brain `ui.rs` 2708→157, `main.rs` 769→257; desk `lib.rs` 1230→390 with `routes/{chat,runs,workspace,skills,system}.rs`. `orchestrator.rs` (835) and `neon.rs` (521) remain grandfathered |
| 1.5 | Remove every `unwrap()`/`expect()` outside tests; `MoshError` with `thiserror` + `ResponseError` | **done** (25 → 1 documented invariant; `MoshError` in `mosh-types`) |
| 1.6 | CI: fmt, clippy, tests, `cargo deny`, gitleaks, existing JS tests | **done** (deny advisory until a lockfile exists — ADR 0008) |
| 1.7 | Dockerfile with a dependency cache layer (`cargo-chef`) | **done** (4 stages + a CI structural check; no image can be built here) |
| 1.8 | `docs/DECISIONS.md`, `docs/QUESTIONS.md` | **done** (ADR 0001–0009, Q-0001–Q-0005) |
| 2.1 | Security policy as a tested crate: origin allow-list, response headers, rate limit, runtime mode | **done** — `mosh-security`: 32 rules across `tests/boundary.rs` and `tests/limits.rs`, ADR 0009 |
| 2.2 | Wire the policy into the brain: CORS allow-list replaces `Cors::permissive()`, headers on every response, per-client limit on `/api/chat`, unsafe start refused | **done** — `boundary` middleware; the grant now belongs to the resolved account, not to a header (see `QUOTA.md`) |
| 2.3 | Secrets at rest, audit log, CSRF decision written down | **done** — bridge token in `.mosh-desk/token` at 0600 (DPAPI on Windows), never serialised, never returned to the page; append-only `audit.log`; no CSRF token, and `docs/SECURITY.md` says why |
| 6.1 | A produced file is named after what it is | **done** — `artifacts.rs`, 10 tests; `q14261_chat.html` is gone |
| 6.2 | The desk stops inventing work it never did | **done** — `offline.rs` replaces the hardcoded storefront; a run where nothing answered is never reported ready |
| 6.3 | The run surface: a document, its files, and a preview panel | **done** — `renderRun` + `output.js`; the orchestration card is gone |
| 10.1 | The output surface speaks four languages | **done** — catalogue 8 → 35 keys, en/fr/ar/derja |
| 5.1 | Tool calling in `mosh-llm`: transcript, wire format, `Transport` trait, one corrective retry | **done** — non-streaming on purpose; streamed calls are assembled by index and wait on 5.3 |
| 5.2 | The agent loop: plan → call tool → observe, reads only, bounded by rounds | **done** — `mosh-agent::Loop`; every call gets a result under its own id, so a refusal is still a turn |
| 3 | Rolling summaries for a transcript that outgrows its budget | **done** — `mosh-agent::summary`; the task and the newest turns survive, the middle becomes a note naming the tools it covered. Compression is by rule, not a model call, so it is exact in a fixture |
| 4 | Mermaid and SVG in the chat | **done** — `ui/diagram.js`; Mermaid is drawn on request from a pinned 11.4.1 served at a vendored path, SVG is rebuilt from an allow-list before insertion (script, handlers and external refs dropped) |
| 6 | Memory: a `Store` trait, project-scoped notes, and a secret detector | **done** — `mosh-store::Store` + `MemoryStore`, `mosh-memory::LongTerm`; a credential is refused before it reaches the store |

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
- [ ] No file exceeds the size limits — **the brain is clean and `apps/desk/src/lib.rs` is off
  the ratchet at 271 lines** (the end-to-end test moved to `gateway_flow_tests.rs`); four files
  remain grandfathered: `orchestrator.rs` 688 (was 835), `neon.rs` 521, `storage.rs` 599 (was
  619, after a second writer was deleted) and `crates/mosh-server/src/agent.rs` 681. Ceilings are
  lowered whenever a file shrinks, so a split cannot be paid for with new lines.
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

### Which tier a request actually gets (fixed 2026-12-08)

The table above was the *intent*, and for agent work it was not what ran: `brain::complete_once`
hard-coded `Role::Thinking`, so every workforce agent — the page builder included — went to Groq
even with an Arena key configured. Routing is now decided by the caller:

- **Agents:** `agent::tier_for` — `ui_builder`, `coder`, `neon_db`, `analyst` → `coding`;
  reviewers, writers, summarisers, translators, explainers → `thinking`.
- **Desk chat:** build mode → `coding`, plan mode → `thinking` (unchanged, and now load-bearing).
- Skill text was never the missing piece: `routes/chat.rs` prepends `[Uploaded Skills]` and
  `orchestrator.rs` sends `=== UPLOADED SKILL FILES (MUST HONOR) ===` at 6000 chars per skill.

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

## Generated pages: one retry, judged by structure (2026-12-08)

"Still too ugly and too basic" was a page with no `<title>`, no viewport, no styles and one `<div>`.
Rather than a stricter prompt (the model was already ignoring one), the desk now reads the answer:

- `page_quality::inspect_page` names what is absent — `<title>`, viewport meta, any styling, three
  structural sections, no lorem ipsum.
- `page_retry::with_retry` re-asks **once**, with the defect list in the prompt, and keeps the
  retry only if it has fewer defects. Page builders only (`ui_builder`); a reviewer's prose has no
  title and should not be asked for one. The first answer is the fallback, so the retry can change
  a run but never break it.

## File names come from the page, never the request (2026-12-08)

`review-coder-output-confirm.css` was the task text slugged by `task_name`; a stylesheet beside a
page is now named after its page. Precedence: `declared_name` → `<title>` (capped to five words) →
referenced `<link href>` → first file of its kind → the page's own stem → position. `task_name` is
deleted. See [DECISIONS.md](DECISIONS.md) 0012.

## The surface is rebuilt, and the date is a fact (2026-12-08)

Reported from a real session, and fixed in four places:

| Reported | Cause | Where |
|---|---|---|
| "the copy button keep flashing" | the transcript was re-rendered per token and "copied" lived in markup that was rebuilt each time | `apps/workspace` — `CopyButton` keyed by text, message identity kept by React |
| "the agent doesn't run the preview" | nothing opened the panel, a produced file carried no path, and the desk's `X-Frame-Options: SAMEORIGIN` refused a frame from another port | `Preview` opens on the first produced page; the tree resolves the key; `/preview/...` re-serves the document |
| "the agent date is 2025" | a model has no clock | `prompts::date_line()` on every turn, leader and workforce alike |
| "REBUILD THE UI … to NextJS" | 4,500 lines of hand-written DOM | `apps/workspace` (Next.js 16, App Router) |

The new surface runs on `:3200` beside the desk on `:3000`, and talks to it only through its own
server-side `/desk` proxy — the desk's same-origin rule is unchanged. `make workspace`. The old page
is still served at `/` as the fallback and is no longer where features go. Identity, layout and the
proxy's allow-list are in `apps/workspace/README.md`; the decision is [DECISIONS.md](DECISIONS.md)
0013.

## CI runs again (2026-12-09)

The account block is gone: the repository was made public, and public repositories get
unlimited Actions minutes, so there is nothing to bill. The pipeline is **green end to end**
for the first time in this project's history — clippy, 147 workspace tests, both release
binaries, the browser suites, account isolation against Postgres, the Neon review flow,
the Groq failover regressions, and the end-to-end smoke test.

What that first real build found, which no amount of local checking had:

- the desk could not be compiled at all in seven different ways, including a naming rule from
  phase 6.1 that was wired to nothing;
- a cross-origin write was accepted, because the loopback exemption in the new Host check had
  been reused for the Origin check (fixed the same day, with tests that tie the two together);
- two unit tests were measuring the wrong string and one was asserting a key that a security
  change had correctly removed;
- a run's `merged_summary` was built and then discarded, so a failed run answered by echoing
  the question;
- the live suite's preview test asserted against a file nothing had written, using a key
  prefix the real reader does not accept;
- the smoke test uploaded a skill and then asserted the file list was empty.

`Cargo.lock` is now produced by CI (Q-0003): the `CI` workflow uploads the resolution it built
and tested, and `lockfile.yml` commits it. It takes effect on `main`, because `workflow_run`
only fires for workflows that live on the default branch.

## Open questions blocking later work## Open questions blocking later work

- ~~**Q-0001**~~ — answered: rebuild in place.
- ~~**Q-0002**~~ — answered: the stale branches were deleted.
- **Q-0003** — who generates and commits `Cargo.lock`? Until then the dependency audit
  stays advisory and deploys are not reproducible. **Still open, and still the reason the
  audit is advisory.**
- **Q-0005** — where may an agent run `shell`/`git`? Sandboxed workspace today; `bwrap` if
  you want real projects. Default taken: the workspace jail.

## Notes for the next session

- Rust cannot be installed in this environment (`static.rust-lang.org`, `sh.rustup.rs` and
  `crates.io` are unreachable), so **CI is the compiler**. Push to the branch, then read the
  step list and annotations with `gh`. CI logs themselves live on a blocked host.
- `scripts/check-paths.sh` catches layout mistakes in seconds; run it before pushing.
- The desk's tests and the server's Python suites resolve the repo root with
  `../../..` and `parents[3]` respectively. Changing the tree depth means updating both,
  and the guard will tell you if you miss one.

## The workspace surface: what the browser found (2026-12-08)

`apps/workspace` could not be opened in a browser in earlier turns — the sandbox has no
`libnss4`/`libnspr4` and is not root. The repo's own route worked once the runtime was inflated
properly (`ChromiumModule.inflate` is on the **module**, is async, and only unpacks when
`/tmp/al2023` does not yet exist — an earlier call resolved against a stale empty directory).
With it running, the checks went from "could not run" to 15/15, and each failure was a real
defect rather than a test detail:

| Reported | Cause | Where |
| --- | --- | --- |
| page renders, nothing is clickable | Next 16 blocks dev resources for an origin not in `allowedDevOrigins`; hydration stalls silently | `apps/workspace/next.config.ts` |
| "Cannot reach the desk: no route for `/api/desk/api/desk/state`" | the catch-all rebuilt the path with its own `/api/desk` prefix, doubling it | `src/app/desk/[...path]/route.ts` |
| a finished answer blanks for a frame | the streamed text was cleared on `stream-end`, before the refetch carried it; a failed refetch left it blank | `src/lib/store.ts` |
| the app opens a preview over history on load | auto-open fired for any run already `ready` | `src/components/RunCard.tsx` |
| Copy button "flashing" | (already fixed by construction) | `CopyButton` keyed on `text` |
| Files tab shows `chat-1` / `answer-1` | storage ids reached the UI | `src/components/Settings.tsx` |

Three of those were fixture bugs in `checks/mock-desk.cjs` — the send handler read the id from
the wrong path segment, `execute` always ran `chats[0]`, and the mock persisted the answer after
the terminal event while the desk persists before it. The checks are only worth their green when
the fixture behaves like the thing it stands in for, so those were fixed in the mock, not the app.

## A date in every prompt (2026-12-08)

A generated page carried a 2025 footer. The model had no clock, and a footer is exactly where
that shows. `prompts::date_line()` (UTC, `%A, %-d %B %Y`) is now appended to the leader prompt by
`system_prompt_on` and to every workforce agent's system message in `agent::workforce_respond`.
One function, two callers: a date written twice is a date that disagrees after one edit. The
unit test pins a fixed day, so the assertion is not "contains 2026".

## The surface was hiding the desk's own answer (2026-12-11)

"Continue with GitHub is missing" was not a missing feature. The desk *has* sign-in, and it was
telling the workspace exactly what was wrong:

```json
401 {"error":"Continue with GitHub","login_url":"/auth/login"}
```

The proxy forwarded the status, and `api.ts` turned every non-2xx into a bare `Error` — so a desk
with accounts, answering perfectly, was rendered as **"Cannot reach the desk"**. A sentence about a
process, for a problem that has a button. Two things were wrong and both are fixed:

- `SignedOut` is now its own error type, and the banner is chosen by kind: `signin` offers the way
  in, `offline` names the process to start, `other` says what the desk refused.
- The proxy was also **dropping `set-cookie`**, so a signed-in browser's session never reached the
  desk and every call after signing in would still have been 401.

The round trip has three parts, and each one is a small trap:

| Step | Trap | Where |
| --- | --- | --- |
| `/signin/start` re-points the desk's login redirect at this app | the desk sends `return_to` to *its own* origin, so the login finishes on the old page | `app/signin/[...step]/route.ts` |
| `/signin/callback` forwards the code and adopts the desk's cookie | `req.nextUrl.origin` on a `0.0.0.0` bind is `http://0.0.0.0:3200` — an address no browser returns to; and a `Secure` cookie over plain HTTP is discarded **silently** | same |
| `POST /signin/leave` ends the session | the desk refuses a write whose `Origin` is not its own, so logout is made server-side | same |

Verified in Chromium against `checks/gated-desk.cjs` (10/10): the signed-out banner, the door on an
empty screen, no composer for someone who cannot send, sign-in, the session working, and sign-out
returning to the banner. `MOSH_DESK_URL` pointed at either of two ports, so the origin logic is not
passing by coincidence of 3200.

## The theme was brown because it was built from the paper (2026-12-11)

The old palette was derived from the cream ground of `logo.png`, which made the whole product look
like a document from 2009. The logo keeps its gold; the room is rebuilt from the ink instead:
graphite with a faint violet cast, a lifted champagne for the one signal, and answers set in a
reading serif while the interface stays in a tight sans. Dark is the designed default — most people
will see it — with light as the same design with the lights on.

Two more real defects came out of looking at it:

- The welcome was centred with `margin-inline: auto` while the transcript had its own width, so the
  first screen started 200px to the right of where the first answer would begin.
- The stream's auto-follow measured `documentElement` — the page never scrolls, so it always read
  as "near the bottom" and could pull the view down while someone was reading an earlier turn.
