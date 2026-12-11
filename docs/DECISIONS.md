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

## 0011 — A blocked image is reported, not hidden

**Context.** A generated landing page shipped with three `picsum.photos` images. The preview's CSP
refused them, which is 0010 working exactly as written. The page rendered with three empty cards
and nothing said why: a blocked image is not a broken image, it is a `0x0` element with no
placeholder, so the person saw a page that looked finished and was missing its content. The model
had been told "no remote images" and wrote them anyway.

**Decision.** Two changes, and the policy stays as it is.

1. The prompt names the failure instead of the rule: **"no image may come from the internet"**,
   with the shape to avoid (`<img src="https://...">`) and what it costs (nothing renders, the page
   ships with a hole). A rule a model can read as advice about hostnames became a sentence about
   what it writes.
2. The preview panel reads the page's own markup and says what the policy is about to drop — how
   many images, and why. It counts **remote** images only: a relative `src` is served by the
   preview itself, and a warning about a page that renders perfectly is the fastest way to teach a
   person to ignore warnings. It is derived from the source with `DOMParser`, because the frame is
   sandboxed without `allow-same-origin` and the desk genuinely cannot inspect what loaded.

**Because.** The rule exists so a page cannot phone home through a pixel, and that reason has not
changed. What was wrong was the silence. A policy that fails visibly is enforceable; one that fails
invisibly is indistinguishable from a bug in the page, and gets investigated as one — which is how
this was found.

**Rejected:** Allowing a stock-photo host. It would have made this page work and made every future
page able to beacon to that host, and the preview's ability to send nothing out is worth more than
one landing page's product photos.

**Rejected:** Removing the remote images from the rendered page before insertion. The preview frame
is exactly what the person would get; rewriting the model's output means the preview stops being
evidence of what was produced.

**Revisit:** If generated pages genuinely need photography, the answer is an image tool that writes
bytes into the conversation's own folder, not a grant to a third-party host.

## 0012 — Work that produces a deliverable runs on the expensive tier; one retry, judged by structure

**Context.** A generated landing page came back thin: no `<title>`, no sections, a single `<div>`
with a heading. The cause was not the prompt and not the skills — skills reach the model
(`[Uploaded Skills]`, 3000 chars each, on the chat route; 6000 chars each, as a MUST HONOR block,
for agent runs). The cause was routing: `brain::complete_once` asked for `Role::Thinking`
unconditionally, so a configured Arena key sat unused and every agent, including the page builder,
ran on the model kept for chatting. Two questions followed: what decides the tier, and what
happens when a page is still bad.

**Decision.**

1. **The agent decides the tier, not the message.** `agent::tier_for` puts `ui_builder`, `coder`,
   `neon_db` and `analyst` on `coding` (Arena, pinned, temperature 0.2) and everyone else on
   `thinking` (Groq). The desk's own mode does the same for chat: build → coding, plan → thinking.
2. **One self-critique retry, for page builders only.** `page_quality::inspect_page` reads the
   largest HTML block and names what is absent — `<title>`, viewport, any styling, three
   structural sections, real copy instead of lorem ipsum. `page_retry::with_retry` re-asks once,
   with that list in the prompt, and keeps the retry only if it has fewer defects. A failed,
   empty, or equally bare retry leaves the first answer in place.
3. **File names come from the page, never from the request.** Naming is `declared_name` →
   `<title>` (capped at five words) → the referenced `<link href>` → the first file of its kind →
   the page's own stem → position. `task_name` is deleted: a stylesheet called
   `review-coder-output-confirm.css` was the task text slugged, which told the person nothing
   about the page they were looking at.

**Because.** The expensive tier exists to make output that shows on screen, and the cheap tier
exists to make conversation cheap. Asking the *message* which one it needs is the wrong input:
`contains("code")` matches "encode", "decode" and "explain this code", and `Role::parse` already
refuses to guess an unknown role for the same reason. The agent's identity is known before the
request is made, so it is the honest input.

The retry is bounded at one because a model that ignored the prompt's quality rules twice is not
one sentence away from success, and unbounded repair is how a one-minute task becomes a five-minute
one with the same result. The checks are structural rather than aesthetic because a wrong proxy for
taste sends a good page back to be made worse.

**Rejected:** A keyword router on the request text. Shown to match the wrong requests, and it
contradicts the existing rule that an unknown `role` is a `422` rather than a guess.

**Rejected:** Retrying every agent. A reviewer's answer has no `<title>` and never should; a
critique aimed at prose is noise delivered in an authoritative voice. `coder` is excluded too — it
returns a diff as often as a page, and a diff has no sections to count.

**Rejected:** Keeping `task_name` as a last resort. It is never right: a file named after the
request describes a conversation, not a document, and the page's own `<title>` or stem is always
available by the time a name is needed.

**Revisit:** If retries show up often in runs for the same agent, the prompt is the thing to fix —
a retry rate near zero is the target, and a high one means the roster prompt is not being read.

## 0013 — The surface is a Next.js app, and every prompt carries the date

**Context.** Three things were reported from a real session. A page came back "ugly and basic" and
then, on a second attempt, "somehow very better" — the routing fix working, at the cost of
unpredictability. The copy button flashed while an answer streamed. The preview never opened. A page
was dated 2025 because the model has no clock. And the surface itself was 4,500 lines of hand-written
HTML, CSS and DOM code in `apps/desk/src/ui/`, with the bugs that hand-written surfaces accumulate.

**Decision.**

1. **The date is sent, every turn.** `prompts::system_prompt` appends a line built from
   `chrono::Utc::now()`, and `agent::workforce_respond` gives every workforce agent the same line
   from `prompts::date_line()`. Both take the clock through a `_on` variant so a test can assert a
   specific day. UTC is named as UTC: a wrong local date is worse than an honest timezone, and the
   desk does not know where the browser is.
2. **The surface is rebuilt in `apps/workspace` (Next.js App Router), not replaced in place.** The
   Rust `/api/desk/*` surface is untouched; the new app is a client of it. The old page stays served
   at `/` as the fallback the Rust tests assert against, and stops being where features go.
3. **A same-origin proxy is the price of a separate app.** The desk refuses a cross-origin write
   (`auth.rs`), correctly, so the browser calls `/desk/*` on the workspace and the workspace
   forwards. The path is allow-listed to `/api/desk/`, and the token never leaves the server.
4. **The preview is re-served, not framed across origins.** The desk's preview sends
   `X-Frame-Options: SAMEORIGIN`, which is right for model-written code; framing it from another
   port is refused silently and leaves an empty panel. The workspace serves the same bytes from its
   own `/preview/...` and keeps the sandbox.

**Because.** The desk's security posture is sound and should not be relaxed to make a nicer URL: a
weaker same-origin rule is a workspace any page can drive, and a `frame-ancestors *` on generated
content is an invitation to clickjacking. Everything above moves the compromise into the new app,
where it is bounded and visible, instead of into the desk, where it would be a hole.

The date is the cheapest fix in this list and the one with the clearest cause: a model has no clock
and answers from its training cutoff, so a footer said 2025. Nothing can infer the date, so it
cannot be a prompt hint — it has to be a fact sent every turn.

**Rejected:** Porting the old UI's bugs forward by keeping the embedded page as the main surface. Its
structure — re-render the transcript on every token, keep "copied" in markup that is thrown away —
is what produced the flashing button, and a fix inside that structure would have been a patch on a
pattern.

**Rejected:** A trusted-types/`dangerouslySetInnerHTML` markdown path in the new app. The renderer
here builds React elements from a block list, so model-written text cannot inject markup, and a
partial fenced block renders as code that is still arriving rather than as a broken paragraph.

**Rejected:** Calling the desk from the browser with CORS opened up. It would put the desk's token,
and its origin rule, in the browser.

**Revisit:** When the desk and the workspace are served from one origin by a reverse proxy,
`MOSH_DESK_PUBLIC_URL` makes the desk its own origin and the `/desk` forward can be a rewrite. The
allow-list and the sandbox stay either way.
