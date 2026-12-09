# Questions for Nour

Rule 7 of the rebuild plan: ask before destructive or irreversible actions, write the
question here, and keep working on something else. Newest open question first.

Status key: **OPEN** (needs an answer) · **ANSWERED** (decision recorded, link the ADR).

---

## Q-0006 — How should we unblock CI? (ANSWERED — the repository is public)

Every run fails in two seconds before any step executes: *"recent account payments have failed
or your spending limit needs to be increased."* The repository is private and private Actions
minutes are billed. **No code in this repository can work around this**, and until it is
settled nothing is compiled — which means `main` currently has no verification, and the fix for
the last clippy error is itself unverified.

The four options, with the secret-scan evidence that decides the second one, are in
[CI-RUNNING.md](CI-RUNNING.md). The short version:

1. **Settle billing / raise the spending limit** — free minutes are included, so this normally
   costs nothing. This is the only option that keeps CI unattended.
2. **Make the repo public** — public repositories get unlimited free minutes. Scans of the
   tree and of `git log --all -p` found no real secrets, only localhost URLs and test
   assertions. But the pre-rebuild history has not been audited line by line, so **rotate
   anything ever committed here before publishing**.
3. **Run the gate on a machine with a toolchain** — unblocks verification, not convenience.
4. **A second account or an org** — only helps together with option 2.

Whichever is chosen, the first green run should generate and commit `Cargo.lock`, which also
closes Q-0003.

## Q-0005 — Agent execution needs a sandboxed workspace, not an in-process tool loop (OPEN)

Phase 6 needs `fs.edit`, `shell` and `git`. Running those **inside the desk process** would
give a model the operator's whole filesystem and an unsandboxed shell — one bad edit away from
`rm -rf` in a real home directory. Three ways to do it, and this one is genuinely yours to
choose because it trades off capability against safety and setup effort:

1. **Keep the workspace jail only** (`mosh-sandbox::Jail`): writes confined to `~/.mosh/workspace`,
   shell limited to an allowlist of commands (`cargo`, `node`, `python`, `git status`), no network.
   Safe on day one, cannot run an arbitrary project build.
2. **Bubblewrap / `bwrap` on Linux, `sandbox-exec` on macOS**: unprivileged namespaces, read-only
   root mounted, only the project directory writable. This is what real agents do. Needs the
   binary present (Linux: one package; macOS: built in).
3. **Docker container per run** — strongest, but the user must have Docker running, which breaks
   the "download one file and it works" promise of local mode.

My default while you decide: **(1)**, and I write the loop so the sandbox is a trait — switching
to `bwrap` later is one implementation, not a rewrite. I will not ship a shell tool that can
touch anything outside the workspace jail.

---

## Q-0004 — Two manifest lines added to wire `mosh-i18n` into the desk (ANSWERED)

Task D.1 needs the desk page to embed the catalogue (`ui.rs` calls
`mosh_i18n::bundle_json()`), so the branch adds two dependency lines outside Session D's
source lane — flagged here rather than edited silently:

- `apps/desk/Cargo.toml`: `mosh-i18n = { workspace = true }`
- root `Cargo.toml`: `mosh-i18n = { path = "crates/mosh-i18n" }` in `[workspace.dependencies]`

Additive only; no existing line changes, so any conflict is at most "keep both". The
alternative was to duplicate the catalogue inside `app.js` and hold it honest with a Rust
test — rejected because every future translated string would then be written twice.

**What I need (one of):**
1. "fine" — keep both lines, or
2. "don't touch the manifests" — I rewire the screen to a duplicated JS table instead.

**Answer: (1) fine.** Both lines are in `main`; the desk renders from the crate's own tables, and
the browser suite reads the same table out of `catalogue.rs` so the two cannot drift. No
duplicated JS table exists.

---

## Q-0003 — Generate and commit `Cargo.lock`? (ANSWERED — CI generates, `lockfile.yml` commits)

This environment cannot reach crates.io or `static.rust-lang.org`, so I cannot resolve the
dependency graph here. Without a lockfile, every CI run resolves fresh, which makes the
licence/advisory audit non-deterministic (see ADR 0007 and 0008) and means a deploy is not
reproducible.

**What I need (one of):**
1. run `cargo generate-lockfile` on your machine and commit it (one command), or
2. say "let CI do it" — I add a job that generates the lockfile and commits it back, or
3. say "skip for now" — the audit stays advisory.

---

## Q-0002 — Delete the three stale `arena/*` branches left on origin? (ANSWERED)

**Answer: deleted.** All seven `arena/*` branches whose PR had merged or closed were removed from
origin; only `main` and the branch of the session in progress remain. Delete a branch again as
soon as its PR lands.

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

## Q-0001 — Where should the rebuild live? (ANSWERED)

**Answer: rebuild in place** in `Nour-yahyaoui/mosh-workforce`. No fresh repository was created;
`main` carries the rewrite and the history that came with it.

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
