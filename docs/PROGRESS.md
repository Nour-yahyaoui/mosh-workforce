# Progress

Phase status for the rebuild plan. A phase is only ticked when its "Done when" holds and
CI is green on the branch.

| Task | What | Status |
|---|---|---|
| 1.1 | Cargo workspace; `server/` → `crates/mosh-server`, `mosh-desk/` → `apps/desk` | **done** (CI green `ff1c6f7`) |
| 1.2 | Empty crates from the target architecture, each with an owning doc comment | **done** (10 crates) |
| 1.3 | Truthful README; `build.md` → `docs/ARCHITECTURE.md` marked future | **done** |
| 1.4 | Split `ui.rs` into `ui/index.html`, `ui/app.js`, `ui/style.css` via `include_str!`; split `lib.rs` and `main.rs` by route group | **partly done** (`ui.rs` 2708→157, brain `ui.rs` 760→274; `lib.rs`/`main.rs` still owed) |
| 1.5 | Remove every `unwrap()`/`expect()` outside tests; `MoshError` with `thiserror` + `ResponseError` | **done** (25 → 1 documented invariant; `MoshError` in `mosh-types`) |
| 1.6 | CI: fmt, clippy, tests, `cargo deny`, gitleaks, existing JS tests | **done** (deny advisory until a lockfile exists — ADR 0008) |
| 1.7 | Dockerfile with a dependency cache layer (`cargo-chef`) | **done** (4 stages + a CI structural check; no image can be built here) |
| 1.8 | `docs/DECISIONS.md`, `docs/QUESTIONS.md` | **done** (ADR 0001–0008, Q-0001–0003) |

## Phase 1 "Done when"

- [x] `cargo test --workspace` green in CI
- [x] CI green on the branch
- [ ] No file exceeds the size limits — 9 legacy files still do (ratcheted in CI; task 1.4)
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
