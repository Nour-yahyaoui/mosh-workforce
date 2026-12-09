# CI: what was wrong and what changed

> **Resolved 2026-12-09.** The repository was made public, which gives unlimited Actions
> minutes, and the pipeline has been green end to end since. The rest of this file is kept
> because the reasoning still applies to any private repository on a blocked account, and
> because the "what not to do" section is not specific to that incident.

CI is the only Rust compiler this project has. When it cannot start, `main` has no
verification at all — not a red build, an *absent* one, which is worse because a red build is
a signal and a missing build looks like nothing is wrong.

As of 2026-12-09 every workflow run fails in about two seconds with:

> The job was not started because recent account payments have failed or your spending limit
> needs to be increased.

No step runs. Nothing is compiled. The failure is on the account, not in the code.

## Why this happens

`Nour-yahyaoui/mosh-workforce` is **private**. GitHub Actions minutes on a private repository
are billed to the account. When billing is in arrears or a spending limit blocks the charge,
GitHub declines to start the job rather than run it and bill later.

Nothing in this repository can work around that. A workflow cannot pay for itself, and adding
steps or changing `runs-on` does not help while the account is blocked.

## The options, cheapest first

### 1. Add a spending limit or settle the balance (best)

<https://github.com/settings/billing> → *Plans and usage* → *Spending limits*.

A free personal account includes 2,000 Actions minutes per month. The usual cause is not that
the free minutes ran out but that a spending limit of `$0` was set and then a charge was
attempted; raising it to a small non-zero amount (or clearing the failed payment method) lets
the included minutes be used again.

This costs nothing if usage stays inside the free allowance, and it is the only option that
keeps CI running unattended.

### 2. Make the repository public

**Public repositories get unlimited Actions minutes on standard runners.** There is no billing
involved, so this sidesteps the block entirely and permanently.

Two checks were run before writing this down, because a public repo publishes everything:

- **No secrets in the working tree.** `gitleaks` already runs as a CI step and passes. A scan
  for `sk-`, `ghp_`, `AKIA`, `xoxb-` and PEM private keys found only test fixtures.
- **No secrets in history.** `git log --all -p` scanned for the same patterns. Everything that
  matched was a local development URL (`postgres://user:password@127.0.0.1`) or a test
  assertion about rejecting a bad URL. There are no committed `.env` files; `.env.example` is
  a template with placeholders and nothing else.

What publishing *does* expose: the full history, every commit message, the issue and PR
history, and the workflow logs — including the logs of any run that ever printed an
environment variable by accident. The current tree is clean, but this repository has history
from before the rebuild, and nobody has audited that older history line by line. If those
early commits ever held a real key, that key is already in the history and publishing would
reveal it. **Rotate anything you have ever put in this repo before making it public**, then
publish.

Command, when you have decided:

```bash
gh api -X PATCH repos/Nour-yahyaoui/mosh-workforce -F private=false
```

### 3. Run the gate somewhere else

`Dockerfile` builds both binaries, and `.github/workflows/ci.yml` is a list of plain commands.
Any machine with a Rust toolchain can run the same steps:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
node apps/desk/tests/*.mjs
```

This unblocks *verification* without touching billing, at the cost of it being a thing a
person has to remember to do. It is what this session did — and the reason the seven compile
errors in PR #359 were found one at a time instead of all at once.

### 4. A second account, or an organisation on a free plan

An organisation with public repositories has the same unlimited-minutes rule. This only helps
in combination with option 2, and moving the repo means re-pointing the Vercel project and
anything else holding a hook.

## What is blocked right now

- `main` at `1208be3` has **never been built**. The last commit that compiled was `62e3f78`,
  which failed on one `DPAPI` reference; that is fixed, but the fix itself is unverified.
- `Cargo.lock` does not exist, so `cargo-deny` runs in advisory mode (Q-0003 in
  `docs/QUESTIONS.md`). The first green CI run should generate and commit it, which also makes
  the audit enforcement real.
- Nothing can be merged on evidence until one of the options above is chosen.

## What not to do

Do not mark the CI job `continue-on-error` or delete the failing steps to get a green badge.
A green badge produced by removing the check is the exact failure mode this document exists to
prevent: the project would then claim verification it does not have.
