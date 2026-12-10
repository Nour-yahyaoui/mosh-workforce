# Mosh — how we finish this together (session guide)

Read this whole file before touching anything. It is the contract between four coding
sessions working on one repository. It says what Mosh is, what state it is in today, which
files each session owns, how a session proves its work, and how work gets merged.

Owner: **Nour**. Engineer of record for merges: **Session A** (the Arena session that has
been on this repository from the start). Workers: **Session B**, **Session C**, **Session D**.

Plan of record: the Drive document `README-mosh-rebuild.md` — thirteen phases from a chat
shell to a real agent. This guide does not replace it; it says where we are inside it and
who does which piece next.

---

## 1. The product, in five sentences

Mosh is a daily-use AI agent — it chats, codes, edits files, reviews, runs tests and
remembers — built for Tunisians: it speaks **Derja, Arabic, French and English** mixed in one
sentence, prices in **TND**, and works with **no foreign card**. It runs two ways from one
codebase: **cloud** (SaaS) or **fully local** with Ollama (`MOSH_MODE=local`). Every user gets
a **free daily grant** of heavy work so nothing is paywalled on first use; billing exists but
is **switched off** (`BILLING_ENABLED=false`). Stack is fixed: **Rust/Actix** for the brain
and desk, **Next.js** for the console, **Vue/Vite** for the landing page — no language changes.

## 2. The repository as it stands

```
crates/
  mosh-server/     the brain: Actix HTTP + SSE API ("mosh-brain", :8080)
  mosh-desk/       (unused placeholder; the real desk is apps/desk)
  mosh-types/      shared structs + MoshError (thiserror + ResponseError)
  mosh-quota/      plans, daily grants, local-day calendar  ← built, in use
  mosh-llm/        provider trait (empty, phase 3)
  mosh-agent/      agent loop (empty, phase 5)
  mosh-tools/      fs/shell/git/search tools (empty, phase 6)
  mosh-sandbox/    path jail, command runner (empty)
  mosh-memory/     memory + retrieval (empty, phase 7)
  mosh-store/      Store trait, Pg + SQLite (empty, phase 4)
  mosh-billing/    payment providers, off (empty, phase 9)
  mosh-i18n/       ar/fr/en/Derja catalogue (empty, phase 10)
apps/desk/         the local console: Actix server + embedded UI (:3000)
registry/          agents + skills (versioned markdown/TOML)
scripts/           check-paths.sh (layout guard, run it)
docs/              ARCHITECTURE, DECISIONS (ADR log), PROGRESS, QUESTIONS, QUOTA, PROVIDERS
.github/workflows/ci.yml   the only compiler we have — see §5
```

`apps/desk` is not a separate product. It is the same brain started locally; one codebase,
two run modes.

**Runtime reality check.** Many crates are still a doc comment and nothing else. The working
code today is concentrated in `crates/mosh-server` (brain, providers, tools-as-text-utilities,
quota gate, channels) and `apps/desk` (UI, local storage, orchestration, Neon flow, Wall).

## 3. Where we are in the thirteen phases

| Phase | State | Notes |
|---|---|---|
| 1 Foundation | **nearly done** | workspace, 10 crates, truthful README, CI (fmt, clippy, tests, deny, gitleaks), Dockerfile, ADRs. Remaining: size splits (see below) |
| 2 Security | **brain done, desk owed** | `mosh-security` (ADR 0009): exact origin allow-list, CSP + frame/sniff/referrer/permissions headers, per-client limit on `/api/chat`, unsafe start refused. Still open: the **desk's** `Cors::permissive()`, CSRF token, keys encrypted at rest, audit log |
| 3 Providers | **partly built, differently** | two roles (`thinking`/`coding`), Groq pool with six-key failover, Arena pinned. There is **no `LlmProvider` trait** yet; `provider.rs` is the de-facto adapter. Ollama does not exist |
| 4 Local mode | **not started** | desk defaults its brain URL to the public Render instance; no SQLite, no first-run wizard |
| 5 Agent loop | **partial prototype** | `apps/desk/src/orchestrator.rs` runs local agents through `/agents`; no approval/diff/edit loop in the brain |
| 6 Tools | **not started** | `crates/mosh-server/src/tools.rs` is 30 text utilities — genuinely useful, but not `fs.read`, `fs.edit`, `shell`, `git` |
| 7 Memory | **partial** | per-chat JSON in the desk; no cross-chat memory in the brain |
| 8 Plans & quotas | **done for the free tier** | see `docs/QUOTA.md`; Pro unreachable until billing on |
| 9 Billing | off by design | crate is empty; correct until there is a payment path |
| 10 Tunisian fit | not started | i18n crate is a doc comment; every user-visible string is still English |
| 11 Evals & ops | not started | no `evals/`, no tracing/metrics |
| 12 Polish | not started | |
| 13 Launch | not started | |

Additions that are **not** in the original plan and are already shipped:
provider role routing (`docs/PROVIDERS.md`), the free daily grant (`docs/QUOTA.md`), the
Arena Wall bridge, the local `/agents` gateway, and the Neon consent flow.

### The size ratchet (applies to everyone)

CI refuses a Rust file over **400 lines** unless it is listed in `GRANDFATHERED` in
`.github/workflows/ci.yml`, and a listed file may **shrink but never grow**. Current state:

| File | Lines | Ceiling | Owner |
|---|---|---|---|
| `apps/desk/src/orchestrator.rs` | 688 | 688 | desk |
| `apps/desk/src/neon.rs` | 521 | 521 | desk |
| `apps/desk/src/storage.rs` | 599 | 599 | desk |
| `crates/mosh-server/src/agent.rs` | 681 | 681 | brain |

`apps/desk/src/lib.rs` has **left the ratchet**: the chat flow moved to `routes/chat.rs` and the
end-to-end test to `gateway_flow_tests.rs`, and the file is 271 lines. `tools.rs` and the desk's
three oversized files remain. `storage.rs` grew by the audit log (task 2.3) and has since lost
`save_artifact`, a second writer with a different layout; the ceiling came down with it. A ratchet
stops growth you did not mean, and it lowers when the code does. **If your change makes
a grandfathered file bigger, CI fails** — split first, then add. The table above is generated
from `GRANDFATHERED` in `.github/workflows/ci.yml`; if they disagree, the workflow is right.

## 4. Rules that bind every session

Straight from the plan, plus what this repository has already cost us:

1. **One task = one small commit**, message `phase-X.Y: what changed`. Say what changed and
   why; never "fix things".
2. **Tests first** for logic (quota, routing, path jail, billing, anything with a limit).
2a. **Commit as \`Nour-Yahyaoui <nourryahyaoui@gmail.com>\`.** A \`users.noreply.github.com\`
   address attributes the work to nobody, and the merge log is the record of who built this.
   Check before every push: \`git log --format='%an <%ae>' -1\`. Fix a wrong one with
   \`git rebase origin/main --exec 'git commit --amend --no-edit --author="Nour-Yahyaoui <nourryahyaoui@gmail.com>"'\`
   — on your own branch only, never on one someone else is building on.

3. **Never commit secrets.** `.env.example` holds placeholders only. The Arena key is a bare
   `ARENA_API_KEY` in the environment — never in a file, never in a log line.
4. **Never break an earlier phase.** Your branch must be green before you push.
5. **≤400 lines per Rust file, ≤300 per TS/Vue file.** Split instead of growing.
6. **No `unwrap()` / `expect()` outside tests.** Use `MoshError` / typed errors.
7. **Ask before destructive or irreversible actions.** Write the question in
   `docs/QUESTIONS.md` and continue with other work.
8. **Keep docs true in the same commit.** A doc that describes code that does not exist is a
   bug; this repository already had to delete a README that invented four crates.
9. **Every user-visible string needs 4 languages** (ar, fr, en, Derja-Arabic). `mosh-i18n` is
   the home for them; no hardcoded UI text.
10. **Git identity is fixed:** author `Nour-Yahyaoui
    <177131499+Nour-yahyaoui@users.noreply.github.com>`. No `Co-authored-by:` trailers, no
    other committer, no "generated with" lines. The user is the sole author.
11. **Commit messages are meaningful** — the subject says what changed.

### Two hard-won traps in this repository

- **CI is the compiler.** `cargo` cannot be installed in these sandboxes. You cannot build,
  lint or test Rust locally; CI is the only place it happens. Push and read the result:
  `gh run list`, then `gh api repos/Nour-yahyaoui/mosh-workforce/check-runs/<job>/annotations`
  (`gh run view --log` is blocked). Budget ~10 minutes per verification round.
- **Moving code by text slicing loses code silently.** It has happened three times here: a
  handler's `#[post]` attribute stayed behind while the `fn` moved, a struct was left with a
  bare `#[derive]`, a file lost its helpers. After any move, run the validator in §6.

## 5. How a session proves its work

Run all of these before you push. They are fast and they catch the mistakes CI charges ten
minutes for.

```bash
./scripts/check-paths.sh                  # layout / include_str! / test-root guard
node apps/desk/tests/syntax-checks.mjs    # embedded UI syntax
python3 - <<'PY'                          # the size gate, locally
import subprocess
for f in subprocess.run(["git","ls-files","*.rs"],capture_output=True,text=True).stdout.split():
    n = sum(1 for _ in open(f,'rb'))
    if f.startswith(("crates/","apps/")) and n > 400: print(f"{n:5d} {f}")
PY
```

And after any route move or file split — the validator that caught the last three breakages:

```bash
python3 - <<'PY'
import re, glob, pathlib
mods = {p: pathlib.Path(p).read_text() for p in glob.glob("crates/mosh-server/src/**/*.rs", recursive=True)}
main = mods["crates/mosh-server/src/main.rs"]
missing = [m for m in re.findall(r'\.service\(([\w:]+)\)', main)
           if not any(re.search(rf'\bfn {m.split("::")[-1]}\b', t) for t in mods.values())]
print("mounted handlers not found:", missing or "none")
orphans = [(p, i+1) for p, t in mods.items() for i, l in enumerate(t.splitlines())
           if re.match(r'^#\[(get|post|put|delete)', l.strip())
           and not re.match(r'^\s*(pub )?(async )?fn ', next((x for x in t.splitlines()[i+1:] if x.strip()), ''))]
print("attributes with no fn under them:", orphans or "none")
PY
```

Rust specifically:

- Formatting: `rustfmt --edition 2021 --config-path rustfmt.toml --check <file>`. The gate
  skips `crates/mosh-server/` (legacy style) and everything outside `crates/*/src/*.rs`;
  anything you add there must be formatted.
- Clippy runs with `-D warnings`: an unused import, an unused variable, or a doc comment with
  no item under it is a **build failure**. Declare lifetimes; do not leave `Option<u32>`
  where the query returns `Option<(i32,)>`.
- Brace balance and "does the last line end an item" are worth a two-second check after any
  generated edit.

## 6. Division of work

One owner per area. You may **read** anything; you **edit only your own area**. If your task
needs a change in someone else's area, write it in `docs/QUESTIONS.md` (or tell Session A)
instead of editing it — that is how two sessions avoid a conflict that costs an hour.

### Session A — brain, providers, quota, tools core *(this session)*

Owns `crates/mosh-server/**`, `crates/mosh-quota/**`, `crates/mosh-types/**`,
`crates/mosh-llm/**`, `docs/QUOTA.md`, `docs/PROVIDERS.md`. Also the **merge gate**: reviews
every incoming branch and merges what holds up (`§7`).

Next tasks, in order:

- **A.1 (done):** `tools.rs` (1330) is split into `tools/` — catalogue as data plus three
  handler families — and has left the ratchet. Green at `ff5751d`.
- **A.2:** `main.rs` 800 → under 400: move the chat/SSE handler into `chat.rs`, the
  orchestrate planner into `planner.rs`, `auth_gate` into `auth.rs`.
- **A.3:** Phase 2 for the brain only: `Cors` allow-list from `MOSH_ALLOWED_ORIGINS`, security
  headers, `MOSH_AUTH_DISABLED` refusal in production, per-IP rate limit on `/api/chat`.
- **A.4:** Phase 3 — the `LlmProvider` trait in `mosh-llm`, with `OpenAiCompat` covering the
  current Groq path and `Ollama`, keeping the existing six-key failover tests green.

### Session B — the desk app

Owns `apps/desk/**` except `apps/desk/src/ui/brain/` and `apps/desk/tests/*-checks.mjs`
(see D), plus `apps/console/**` and `apps/landing/**` when they exist.

Next tasks, in order:

- **B.1:** split `apps/desk/src/lib.rs` (1230) by route group: `routes/chat.rs`,
  `routes/chats.rs`, `routes/settings.rs`, `routes/agents.rs`. **Split before adding any
  route** — the file may not grow.
- **B.2:** split `orchestrator.rs` (835) and `storage.rs` (444) by responsibility (planning vs
  execution; chats vs skills vs memory).
- **B.3:** Phase 4 groundwork — `MOSH_MODE=local` defaults (bind `127.0.0.1`, no OAuth, SQLite
  path), and remove the default that points the desk at the public Render brain.

### Session C — the agent loop, tools, sandbox, memory

Owns `crates/mosh-agent/**`, `crates/mosh-tools/**`, `crates/mosh-sandbox/**`,
`crates/mosh-memory/**`, `crates/mosh-store/**`, `registry/prompts/**`.

Next tasks, in order:

- **C.1:** the path jail in `mosh-sandbox` (tests first: `..`, absolute paths, symlinks,
  Windows separators) — everything else in phase 6 depends on it.
- **C.2:** `fs.read` / `fs.list` / `fs.search` / `fs.edit` in `mosh-tools` with JSON schemas,
  timeouts, output caps, and an exact-match edit that fails on 0 or >1 matches.
- **C.3:** the loop skeleton in `mosh-agent`: plan → tool → observe → verify, max-step budget,
  streaming events, approval policy. No network, no provider calls yet — injectable.

### Session D — UI, accessibility, i18n, tests, docs polish

Owns `apps/desk/src/ui/**` (that is `app.js`, `index.html`, `style.css`, plus `ui.rs`,
`neon_ui.js` and `wall_ui.js`), `crates/mosh-i18n/**`, `apps/desk/tests/*.mjs`,
`docs/QUESTIONS.md`, `README.md`.

Next tasks, in order:

- **D.1:** `mosh-i18n` — the four-language catalogue with a real API (`t(key, lang)`), starting
  with the strings the grant and the tier toggle already show.
- **D.2:** wire the grant meter and refusal message to that catalogue (four languages), keeping
  the existing layout tests green.
- **D.3:** the browser suite's route guard is now in `apps/desk/tests/route-guard.mjs`; extend
  it to the remaining endpoint-owning modules and keep the leak report at zero.

## 7. How we work together — branches, review, merge

Each session works on **its own `arena/<id>-mosh-workforce` branch** and **never pushes to
another session's branch**. Nothing lands in `main` without review.

**Fork from the branch that is ahead, not blindly from `main`.** At the time of writing
`main` is 60 commits behind the rebuild: it still has `mosh-desk/` and `server/`, no Cargo
workspace, no `docs/SESSIONS.md`. A session that forks `main` will do correct work on a tree
that no longer exists — one already did. Start from the branch named in your brief and confirm
it before writing code:

```bash
git checkout -B arena/<your-id>-mosh-workforce origin/<branch-named-in-your-brief>
ls apps/desk/src/lib.rs docs/SESSIONS.md    # both must exist; if not, stop and ask
```

The loop:

1. **Act** — you take the next task in your lane, on your branch, in small commits.
2. **Prove** — `§5` checks pass locally; then push and wait for the CI run to finish.
3. **Hand over** — open a pull request into `main` with a title that says what changed
   (`phase-2.1: CORS allow-list ...`), and a body listing: what changed, what is untested,
   which files you touched, and any question you added. Say **"ready for review"** in the
   conversation with Session A.
4. **Review** — Session A reads the diff against `main`, checks the rules in `§4` (size,
   `unwrap`, secrets, author identity, docs), and looks for the three known breakages: an
   orphaned attribute, a duplicated item after a move, a lost helper.
5. **Merge** — if it holds up, Session A merges with a message that describes the change (never
   "Merge PR #12"), then deletes the merged `arena/` branch. If it does not, the PR gets a
   comment naming the exact rule and line; fix on your branch and push again — the pull
   request updates itself.
6. **Record** — the merging session updates `docs/PROGRESS.md` and adds an ADR to
   `docs/DECISIONS.md` for any decision someone would otherwise re-litigate. `PROGRESS.md` is
   written only at merge time, by the merger, so two sessions never edit it at once.

Keep pull requests small (one task). A pull request that is green, under 400 lines per file,
and touches only your lane is a five-minute review; a large one costs a day.

### Two things the first round of real PRs taught us

- **A moved file is still held to 400 lines.** Moving a 600-line block into a new file and
  leaving it there fails the same gate the original failed. The receiving file gets its second
  cut in the same task.
- **A jail or boundary check must canonicalise before it compares.** Lexical containment is a
  useful early exit, but the decision has to be made on the resolved path: a root reached
  through a symlink, or an intermediate directory that is a symlink out, both slip past a
  comparison of uncanonicalised paths.

### What gets a PR rejected, in the order it usually happens

1. A grandfathered file got bigger (silently defeats the whole ratchet).
2. An unused import or a dangling doc comment (clippy `-D warnings`).
3. `unwrap()` / `expect()` outside tests.
4. A commit by a co-author or a bot identity.
5. Docs that now lie (a phase ticked that is not done; a file described that moved).
6. Editing outside the session's lane, so the next merge conflicts.
7. A "fix" commit whose message does not say what it fixed.

## 8. Environment reference

```
# core
MOSH_MODE=cloud|local            MOSH_ENV=production|development
MOSH_ALLOWED_ORIGINS=https://mosh.example,http://localhost:3000
# providers (keys are env-only, never committed, never logged)
ARENA_API_KEY=...                # bare name in Render; the coding tier
GROQ_API_KEY_1..6=...            # the thinking tier
# free daily grant
MOSH_FREE_DAILY_REQUESTS=3       # heavy requests per local day (Africa/Tunis)
MOSH_PRO_DAILY_REQUESTS=50       # paid plan; unreachable while billing is off
BILLING_ENABLED=false
# data
DATABASE_URL=postgres://...      # cloud; local mode will use SQLite
MOSH_BRAIN_URL=http://127.0.0.1:8080
MOSH_DESK_PORT=3000  MOSH_DESK_DATA_DIR=.mosh-desk  MOSH_AGENTS_DIR=agents
MOSH_DESK_BIND=127.0.0.1          # default; 0.0.0.0 has to be asked for, and then the desk
                                 # is Profile::Hosted: MOSH_AUTH_DISABLED=1 is refused
MOSH_DESK_PUBLIC_URL=https://desk.example  # behind a proxy; also the origin the account
                                 # gate compares a write's Origin against
```

**The desk has the brain's boundary.** Both servers run one middleware
(`mosh-security-actix`): the same preflight answer, the same header set, the same per-client
limit. What each server declares is only its own limited paths and its own allowed headers — the
desk's list deliberately has no `authorization`, because its page never holds a brain token.
The desk's own origin is always allowed, so it can accept its own writes.

Cost facts that shape design: an Arena key is a **one-time promotional pot with an expiry**,
not a monthly allowance — order keys by expiry and spend the soonest-expiring first. Rate
limits are shared **per workspace**, not per key. Arena never falls back on its own: `402`
retires a key, `422` is a rejected request shape and must fail loudly, `429` carries
`Retry-After`. The free grant exists because of exactly this: the pot is shared, so the
promise has to be per user and bounded — `allowance × max_tokens` per person per day.

## 9. Open questions (in `docs/QUESTIONS.md`, still unanswered)

- **Q-0001** — rebuild in place (taken as the default) or a fresh repository?
- **Q-0002** — delete the three stale `arena/*` branches on origin?
- **Q-0003** — who generates and commits `Cargo.lock`? Until then the dependency audit is
  advisory and deploys are not reproducible.

New questions go in that file, newest first, with a status of OPEN or ANSWERED.

## 10. Definition of done for the whole project

Phase 13's checklist, in short: every phase's "Done when" true and `main` green; secrets
rotated and no key ever in git history; CORS an allow-list of production origins only;
`BILLING_ENABLED=false` confirmed in production; free-quota values chosen from measured cost;
privacy/terms/refund pages in ar/fr/en; a backup restored successfully once; 200 concurrent
chats with no overspend and graceful 429s; a beta with ~30 real Tunisian developers; only then
enable billing, Konnect first, watched for a week.
