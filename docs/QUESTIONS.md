# Questions for Nour

Rule 7 of the rebuild plan: ask before destructive or irreversible actions, write the
question here, and keep working on something else. Newest open question first.

Status key: **OPEN** (needs an answer) · **ANSWERED** (decision recorded, link the ADR).

---

## Q-0003 — Generate and commit `Cargo.lock`? (OPEN)

This environment cannot reach crates.io or `static.rust-lang.org`, so I cannot resolve the
dependency graph here. Without a lockfile, every CI run resolves fresh, which makes the
licence/advisory audit non-deterministic (see ADR 0007 and 0008) and means a deploy is not
reproducible.

**What I need (one of):**
1. run `cargo generate-lockfile` on your machine and commit it (one command), or
2. say "let CI do it" — I add a job that generates the lockfile and commits it back, or
3. say "skip for now" — the audit stays advisory.

---

## Q-0002 — Delete the three stale `arena/*` branches left on origin? (OPEN)

`origin` currently has branches from earlier sessions besides `main` and this branch:

- `arena/08debde5-mosh-workforce` (a825f1f)
- `arena/0e5b3803-mosh-workforce` (5f24932)
- `arena/5f2bd8e3-mosh-workforce` (5a150e8)

**Why I am asking instead of just doing it:** deleting a remote branch that contains
commits not merged into `main` destroys work, and I cannot tell which of these were
merged and then just not cleaned up.

**What I need from you (one of):**
1. "they are merged, delete them" — I delete all three, or
2. "keep N" — tell me which, and I delete the rest, or
3. "leave them" — I add a note here and stop asking.

This matches standing rule R-009 (delete the previous branch after a merge and after
"continue"), which is why I am flagging it rather than silently leaving it.

---

## Q-0001 — Where should the rebuild live? (OPEN)

The plan says "rebuild Mosh". This branch restructures the existing repository phase by
phase, preserving git history and CI. The alternative is a fresh repository that imports
the parts worth keeping.

**Why it matters:** Phase 1 asks for `git mv` of `server/` and `mosh-desk/`, which only
makes sense in-place, but Phase 12 wants a new landing page and app shell — which would
be easier in a clean repo.

**Default I am taking unless you say otherwise:** restructure in place, keep history,
and let `apps/landing` replace the current `web/` site in Phase 12. Say "fresh repo" if
you want the other path.

---

## Answered

_(none yet)_
