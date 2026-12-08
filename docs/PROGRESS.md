# Progress

Phase status for the rebuild plan. A phase is only ticked when its "Done when" holds and
CI is green on the branch.

| Task | What | Status |
|---|---|---|
| 1.1 | Cargo workspace; `server/` → `crates/mosh-server`, `mosh-desk/` → `apps/desk` | **done** (CI green `ff1c6f7`) |
| 1.2 | Empty crates from the target architecture, each with an owning doc comment | **done** (10 crates) |
| 1.3 | Truthful README; `build.md` → `docs/ARCHITECTURE.md` marked future | **done** |
| 1.4 | Split `ui.rs` into `ui/index.html`, `ui/app.js`, `ui/style.css` via `include_str!`; split `lib.rs` and `main.rs` by route group | **not started** |
| 1.5 | Remove every `unwrap()`/`expect()` outside tests; `MoshError` with `thiserror` + `ResponseError` | **not started** |
| 1.6 | CI: fmt, clippy, tests, `cargo deny`, gitleaks, existing JS tests | **done** (deny advisory until a lockfile exists — ADR 0008) |
| 1.7 | Dockerfile with a dependency cache layer (`cargo-chef`) | **not started** |
| 1.8 | `docs/DECISIONS.md`, `docs/QUESTIONS.md` | **done** (ADR 0001–0008, Q-0001–0003) |

## Phase 1 "Done when"

- [x] `cargo test --workspace` green in CI
- [x] CI green on the branch
- [ ] No file exceeds the size limits — 9 legacy files still do (ratcheted in CI; task 1.4)
- [ ] Docker rebuild after a one-line change takes under 2 minutes — task 1.7
- [x] README matches reality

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
