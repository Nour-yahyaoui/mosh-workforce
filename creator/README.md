# Creator — 200-Issue Roadmap Generator

This folder holds the tooling + notes to **create 200 roadmap issues** in the
GitHub repo `Nour-yahyaoui/mosh-workforce`, then begin working through them to
build Mosh toward an enterprise-grade agent.

Read this whole file first if you are picking this up in a fresh session.

---

## Goal

Open **200 roadmap issues** in `Nour-yahyaoui/mosh-workforce` that capture known
+ guessed issues across the whole system (brain, agents, tools, memory, auth,
observability, console, channels, research, files, security, performance,
testing, docs, infra, analytics, devx, compliance, community). Each issue has a
description + acceptance criteria so we can triage and fix them while coding.

## Current state (as of the last session)

- ✅ **21 roadmap labels already created on the repo**:
  `roadmap`, `brain-core`, `orchestration`, `agent-factory`, `tools`, `memory`,
  `auth`, `observability`, `console`, `channels`, `research`, `files`,
  `security`, `performance`, `testing`, `docs`, `infra`, `analytics`, `devx`,
  `developer-experience`, `compliance`, `community`.
- ✅ **Generator script ready** at `creator/create-roadmap-issues.mjs` — defines
  200 distinct issues (title + description + acceptance criteria + category
  label) and creates them via `gh issue create`.
- ❌ **Blocked**: the GitHub token in this sandbox lacks **Issues: write**.
  Every `gh issue create` fails with:
  `403 Resource not accessible by integration` (confirmed on both GraphQL and
  REST; 0 of 200 succeeded, so it is a permission gap, not a rate limit).
  The token can do git/PRs/labels/read-issues but **cannot create issues**.

## What the next session must do (exact steps)

The user has agreed to **reconnect the GitHub app in Arena with a token that
has the `issues` write scope** (a classic PAT with the `issues` scope, or a
fine-grained PAT / GitHub App with "Issues: read & write" on the repo). The
token is supplied through the **Arena GitHub connection** — never in chat.

Once the user says the GitHub connection is updated, do this:

### 1. Verify the connection now has Issues: write

```bash
cd /home/user/pompei-workforce

# Confirm auth is present
gh auth status

# Confirm labels are still there (should list all 21 roadmap labels)
gh label list --repo Nour-yahyaoui/mosh-workforce --json name

# Confirm issues can be created (this is the permission gate).
# Create a single throwaway test issue, then delete it.
gh issue create --repo Nour-yahyaoui/mosh-workforce \
  --title "ROADMAP SETUP TEST — delete me" \
  --body "Temporary connectivity check for the 200-issue roadmap generator."
# If this returns a number (e.g. #5), Issues: write is now working.
# Delete it immediately:
gh issue delete --repo Nour-yahyaoui/mosh-workforce <NUMBER>
```

If the test issue **still fails with 403**, the connection does not yet have
Issues: write — tell the user to reconnect with the `issues` scope and stop here.

### 2. Check no partial/duplicate issues exist

```bash
gh issue list --repo Nour-yahyaoui/mosh-workforce --state all --limit 300 --json number
```

- If the count is **0** → run the generator (step 3).
- If the count is **200** → the run already succeeded; skip to step 4.
- Any other number → investigate before running (the generator is **not
  idempotent** — running it twice creates duplicates).

### 3. Run the generator

```bash
cd /home/user/pompei-workforce
node creator/create-roadmap-issues.mjs
```

It prints `#N created issue #NNN: <title>` per issue and a final
`=== Done: X created, Y failed of 200 ===`. If any fail, re-run only after
checking why (do not blindly re-run — it duplicates).

### 4. Verify the result

```bash
# Count should be 200
gh issue list --repo Nour-yahyaoui/mosh-workforce --state all --limit 300 --json number | node -e "let d='';process.stdin.on('data',c=>d+=c).on('end',()=>console.log('issues:',JSON.parse(d).length))"

# Sample a few from different categories
gh issue list --repo Nour-yahyaoui/mosh-workforce --state all --limit 10 --label brain-core --json number,title
gh issue list --repo Nour-yahyaoui/mosh-workforce --state all --limit 10 --label security --json number,title
gh issue list --repo Nour-yahyaoui/mosh-workforce --state all --limit 10 --label auth --json number,title
```

### 5. Tell the user it's done and propose the next step

Once 200 issues exist, the user wants to **start fixing them while coding**.
Suggest triaging: pick a category (e.g. `security` or `console`), sort by
priority, and start closing issues one by one. Confirm with the user which
category to attack first.

## What the generator creates

- **200 issues**, each labeled `roadmap` + its category label.
- Categories and rough counts: brain-core (12), orchestration (14),
  agent-factory (10), tools (12), memory (12), auth (12), observability (12),
  console (14), channels (12), research (10), files (8), security (12),
  performance (10), testing (10), docs (10), infra (8), analytics (6),
  devx (8), compliance (4), community (2). (Totals ~200.)
- Each body: description + **Acceptance criteria** bullets + a context note.

## Notes / caveats

- The script calls `gh issue create --repo Nour-yahyaoui/mosh-workforce
  --title ... --body ... --label roadmap,<category>` for each issue.
- It is **not idempotent** — only run it when the issue count is 0 (or when you
  intentionally want a fresh set).
- `devx` and `developer-experience` are both valid labels on the repo; the
  script uses `devx`.
- No token is needed in chat — the connection is configured in Arena.
- Branch context: work happens on the repo's issues (not tied to a branch). If
  you also make code changes while fixing issues, follow the standing rules:
  commits on noreply mail, no co-authoring, fast-forward merges, delete the
  arena branch after merging, trigger a Render redeploy after server changes.
