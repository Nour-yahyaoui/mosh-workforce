# Creator — 200-Issue Roadmap Generator

This folder holds the tooling and notes for the **200 roadmap issues** in
`Nour-yahyaoui/mosh-workforce`, tracking Mosh's path toward an enterprise-grade
agent across 20 categories.

---

## Status

- **21 roadmap labels created on the repo**:
  `roadmap`, `brain-core`, `orchestration`, `agent-factory`, `tools`, `memory`,
  `auth`, `observability`, `console`, `channels`, `research`, `files`,
  `security`, `performance`, `testing`, `docs`, `infra`, `analytics`, `devx`,
  `developer-experience`, `compliance`, `community`.
- **Roadmap issues seeded under `Nour-yahyaoui`** across all 20 categories
  (`brain-core`, `orchestration`, `agent-factory`, `tools`, `memory`, `auth`,
  `observability`, `console`, `channels`, `research`, `files`, `security`,
  `performance`, `testing`, `docs`, `infra`, `analytics`, `devx`, `compliance`,
  `community`), with any `github-actions[bot]` duplicates purged.
- **Idempotent & owner-verified generator** at `creator/create-roadmap-issues.mjs`:
  - Verifies `GET /user` is a user account (never `github-actions[bot]`) so
    issues are always authored by `Nour-yahyaoui`.
  - Purges any leftover bot-authored issues via GraphQL `deleteIssue`.
  - Skips any issue whose exact title already exists under a user account.
  - Paces REST issue creation (~1 req/s) with automatic `Retry-After` backoff.

## Re-running (when adding new roadmap items)

From a terminal where `gh` is logged in as `Nour-yahyaoui`:

```bash
node creator/create-roadmap-issues.mjs
```

Or via **Actions → Seed Roadmap Issues → Run workflow** when repository secret
`ROADMAP_PAT` is configured.
