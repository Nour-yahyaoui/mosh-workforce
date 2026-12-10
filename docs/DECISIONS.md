# Decisions (ADR log)

One entry per decision that someone will later ask "why?". A decision with no
"Because" tied to a real fact is a guess, and guesses get rewritten.

Format:

```
## NNNN — <what>

**Date:** YYYY-MM-DD
**Because:** <the fact that forced it>
**Rejected:** <alternative> — because <reason>
**Revisit:** <trigger that would change this>
**Verified:** <source URL + date checked>   (only when it is an external fact)
```

---

## 0001 — One Cargo workspace at the repository root

**Date:** 2026-12-08
**Because:** The brain and the desk were separate crates with two lockfiles and two
`target/` trees, so every dependency compiled twice and a shared type could not be
reused. The rebuild plan (§3) needs shared crates (`mosh-types`, `mosh-llm`, …), which
is only practical with one workspace.
**Rejected:** Keeping two independent crates and publishing internal crates to a
registry — because it adds release plumbing before there is anything to share.
**Revisit:** If a member needs a nightly-only toolchain or a conflicting dependency
version that `[workspace.dependencies]` cannot reconcile.

## 0002 — `server/` → `crates/mosh-server`, `mosh-desk/` → `apps/desk`

**Date:** 2026-12-08
**Because:** The plan's target layout separates reusable libraries (`crates/`) from
shipped applications (`apps/`), and `apps/desk` is an application: it owns a binary,
an embedded UI and a test harness.
**Rejected:** Moving everything under `crates/` — because it blurs the line the next
phases need (`mosh-server` is the API, `mosh-llm`/`mosh-tools` are libraries).
**Revisit:** Never; the layout is part of the agreed plan.

## 0003 — Keep `mosh-desk` as a real Actix server, not an "embedded UI only" library

**Date:** 2026-12-08
**Because:** `apps/desk` serves its own routes, middleware and `#[actix_web::main]`
entry point, and its tests drive that server. Removing Actix from its manifest — an
early mistake in this branch — would have deleted the local product.
**Rejected:** Folding the desk's routes into `mosh-server` — because local mode must
start a desk binary without a cloud brain.
**Revisit:** Phase 4, when `apps/desk` starts the brain in-process and the split is
revisited deliberately.

## 0004 — Resolve workspace paths from `CARGO_MANIFEST_DIR`, never the process cwd

**Date:** 2026-12-08
**Because:** The old code guessed the repository root from `current_dir()` and the
literal folder name `mosh-desk`. After the move that guess is wrong, and the tests run
with `cwd` set to the repo root, so the guess silently pointed at the wrong tree.
**Rejected:** Requiring every caller to `cd` into a specific directory — because the
test harnesses, the Docker image and `make desk` all start from different places.
**Revisit:** If the workspace is ever relocated as a whole into another package.

## 0005 — `scripts/check-paths.sh` guards layout drift in CI

**Date:** 2026-12-08
**Because:** Three separate CI failures in this phase came from path arithmetic
(`include_str!` targets, test-harness roots, `build.rs` inputs) that only failed after
a full compile. A 30-line script catches all of them in seconds.
**Rejected:** Relying on code review — because this class of bug is invisible locally
and costs ~6 minutes per CI iteration to discover.
**Revisit:** If a build-time check (e.g. `cargo build --workspace`) becomes fast enough
that the guard adds no value.

## 0006 — CI lints every workspace member, not just the two binaries

**Date:** 2026-12-08
**Because:** Clippy was scoped to `mosh-brain` and `mosh-desk`; the ten new crates were
never compiled by it, so three crates that did not compile passed lint. `cargo test
--workspace` caught them only much later in the job.
**Rejected:** Adding the new crates to a hardcoded list — because the same blind spot
returns with the next crate. The list now comes from `cargo metadata`.
**Revisit:** When clippy can be run once for the whole workspace with per-package
reporting preserved.

## 0007 — No `Cargo.lock` is committed yet; dependency versions are pinned in `[workspace.dependencies]`

**Date:** 2026-12-08
**Because:** The repository never committed a lockfile, and this environment cannot
reach crates.io to resolve one, so generating it here would be guesswork. The
workspace table pins every direct dependency, and CI resolves fresh.
**Rejected:** Hand-writing a `Cargo.lock` — because a wrong lockfile is worse than none.
**Revisit:** Before the first production deploy. An application should ship a lockfile;
generate it from CI (`cargo generate-lockfile`) or any machine with network access and
commit it in Phase 1.8.

## 0008 — The `cargo-deny` audit is advisory until the lockfile is committed

**Date:** 2026-12-08
**Because:** With no `Cargo.lock` (ADR 0007) the resolver pulls the newest compatible
crate for everything, so duplicate-version and licence findings change from run to run
for reasons unrelated to the change under test. On this branch that turned a dependency
audit into a moving target while the real blocker — a missing lockfile — was still open.
**Rejected:** Loosening `deny.toml` (allowing duplicates, ignoring advisories) — because
that would hide the very signal the audit exists for.
**Revisit:** As soon as `Cargo.lock` is generated and committed. At that point remove
`continue-on-error` and make licence/advisory failures block the merge.
**Open question:** see `docs/QUESTIONS.md` Q-0003 (who generates the lockfile).

## 0009 — Security decisions live in `mosh-security`, and the mode is derived from the bind address

**Date:** 2026-12-09
**Because:** `Cors::permissive()` was in both servers, no response carried a CSP, and
`MOSH_AUTH_DISABLED=1` was legal on any bind — including the public one. Three separate
bugs with one shared cause: the rules were spread across middleware calls and `if`s, so
nothing could be tested without starting a server, and nothing stopped a process from
starting in a combination that must not exist.
**Because (2):** `MOSH_ENV=production` is a promise a deployment can forget to make. What
cannot be forgotten is the address the socket is bound to: a process on `0.0.0.0` is
reachable, therefore production. So `Profile` is *derived* from `BIND`, and
`Runtime::declare` refuses a reachable process with authentication switched off, and one
whose allow-list contains a plaintext remote origin.
**Rejected:** Wildcard CORS with credentials — because `Access-Control-Allow-Origin: *` plus
`Authorization` is a grant to every page on the internet. A wildcard is refused by the
parser, so it cannot be stored by a later caller with a good reason.
**Rejected:** Keying the per-client limit on `X-Forwarded-For` unconditionally — because the
header is client-written; honoring it lets one caller appear as unlimited callers. It is
read only when `MOSH_BEHIND_PROXY=1` says a controlled proxy rewrites it.
**Rejected:** The `x-mosh-plan` header deciding a plan — because a plan is a property of an
account, and letting the desk ask for `pro` is a free upgrade. `quota::current_plan` reads
`BILLING_ENABLED` instead, and both `/api/chat` and `/api/quota` use it.
**Rejected:** Trusting `x-mosh-account` in account mode — because it let a signed-in visitor spend
another account's grant, or name a new owner per request and never run out. The owner is the
account the gate authenticated; the header is read only when accounts are off.
**Revisit:** If the brain is ever deployed without a proxy in front, the per-client limit
becomes per-replica. If a second product ships from this repository with a different
boundary, the policy crate grows a second `Policy` rather than a second implementation.

## 0010 — Previews may load four pinned libraries, from three named hosts

**Context.** Generated pages came out plain because the builder's prompt banned every external
asset: no web fonts, no CDN, no images. The rule existed because the preview's CSP said
`https:`, which is a grant to every host on the internet — the ban was standing in for a policy.

**Decision.** The preview CSP names hosts instead of schemes: `cdn.tailwindcss.com`,
`cdn.jsdelivr.net`, `unpkg.com`. The libraries are pinned — Tailwind, Chart.js 4.4.6, Mermaid
11.4.1, Lucide 0.468.0 — and the builder prompt offers exactly those, at exactly those versions.
`connect-src 'none'` stays: a preview may load a library, and still cannot call out. Images are
`data:` and `blob:` only, so a page cannot phone home through a pixel; illustrations are inline
SVG.

**Because.** A generated page told it may call any host will call any host, and an allow-list is
the only version of "no external assets" that a person can check. The prompt is also the only
place a model can learn the list, so the two must name the same strings — a test in
`preview_policy_tests.rs` reads the prompt and fails if a host is offered and not allowed, or
allowed and not offered.

**Rejected:** Whitelisting whole CDNs and letting the page pick any package — because
`cdn.jsdelivr.net/npm/anything` is an unbounded surface, and the point of the list is that it
fits in a sentence.

**Rejected:** Removing `'unsafe-inline'`/`'unsafe-eval'` — because a single-file page is inline
styles and inline script by construction, and Tailwind's own runtime needs `eval`. A preview is
model-written code in an opaque origin with no credentials and no network back to the desk; the
inline allowance buys the shape of the deliverable, not a capability.

**Revisit:** If a fifth library earns its place, it goes in the prompt, the CSP and the
decision in the same commit. If a hosted provider ever serves previews from a different origin,
`connect-src 'none'` stays and the library list follows the prompt.
