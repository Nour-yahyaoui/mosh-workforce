# Neon in chat

Neon database work is a **conversation**, not a separate dashboard or wizard.
There is no database icon in the composer, no Home database shortcut, no progress
stepper, and no schema/review/SQL blocks inside a setup modal. The **only modal**
is the private connection-string input.

## Normal flow

1. In an ordinary chat, ask, for example, **“Create a Neon database for my project
   tracker”** or **“I want to edit my Neon database.”** The local desk recognizes
   explicit English Neon/database requests; `/neon` is an explicit fallback. The
   catalog's text-only **Discuss database in chat** action starts the same flow.
2. Mosh asks **testing, development, or production** in the transcript, unless
   you already specified the purpose in your request. Answer normally or use one
   of the small inline choices. This does not connect or call the database model.
3. Mosh displays **Connect to Neon privately** in its response. Click it, paste
   your URL into the password input, and grant connection/schema-inspection
   permission with the green **Plug in** button. Never paste the URL into chat;
   the normal send route rejects PostgreSQL URLs before saving/forwarding them.
4. The local Rust PostgreSQL tool connects with verified TLS and performs bounded
   **read-only catalog inspection**: visible ordinary tables, columns/types,
   nullability/defaults, constraints, indexes and schema names. It works when the
   database is empty. Mosh reports the inventory in chat, then reasons about your
   project using that inspection, the selected chat's recent messages, saved
   memory and skills. Existing schemas are not treated as empty new databases.
5. Mosh can ask follow-up questions or answer database questions in normal prose
   instead of inventing a schema. For a concrete change, it emits a typed plan;
   Rust validates/compiles it, and Mosh independently reviews the exact SQL,
   strengths, risks and required changes. Up to three drafts may be reviewed.
6. The explanation, review and **exact proposed SQL** appear as ordinary assistant
   messages in the transcript. Say **“add optional notes”**, **“use the existing
   projects table”**, or ask another question through the normal composer. The
   next turn invalidates the previous approval before replanning; prior SQL stays
   in the history, but only the latest current draft can be approved.
7. Beneath the latest SQL message, type **APPLY <first 12 hash characters>** and
   check execution consent. Production additionally requires a risk-review
   acknowledgement. Approval is bound to the **entire SHA-256 SQL digest**, not
   just the typed prefix. A fresh approval revision ID also prevents replay after
   re-planning even when the resulting SQL is identical. No modal is opened for planning, review or execution.
8. Before writes, the tool re-inspects the catalog. Drift or inspection failure
   blocks execution and asks you to re-plan/re-approve. Otherwise it executes only
   the exact Rust-compiled SQL inside one bounded transaction. An explanation and
   **exact executed SQL** are saved in this chat and local memory. Access stays
   connected for follow-up edits; each subsequent change is re-inspected, reviewed
   and requires a fresh approval. The consumed approval cannot run twice.

The database thread remains scoped to its original chat. **Disconnect database**
revokes access and returns that thread to normal chat. Switching chats does not
move its connection or give another chat its capability. Deleting a chat revokes
its idle/planning/inspection connection; deletion is blocked while its approved
SQL is already executing. Follow-up planning uses
the local installed `/agents/neon_db` gateway, not a GitHub download or a separate
cloud SQL executor. The bundled package is enabled only by Plug in consent.

## Reading actual contents

Catalog inspection does **not** read row values. If you need rows as evidence,
expand **Read sample rows (optional)** below the latest database message:

- Enter an inspected `schema.table`, for example `public.projects`.
- Explicitly permit **reading and sharing** a bounded sample with this chat/AI.
- The `pgsql.inspect` tool constructs its own SELECT, in a read-only transaction,
  for at most five rows and at most 2,000 displayed characters per row. An empty
  table is reported as empty. This is not a full-table export or a COUNT query.
- The exact SELECT and displayed sample appear in the transcript. They become
  ordinary local chat/memory content and may be used by subsequent model calls.
  Context windows remain bounded, so the model may receive only excerpts.
- Sampling invalidates a previous SQL approval. Ask Mosh to revise using the new
  evidence and approve the new SQL before any writes.

**Inspect the privacy implications first.** Neither schemas/defaults nor rows are
universally secret-free. PostgreSQL URLs are redacted, but arbitrary secrets are
not automatically detectable. Do not share sensitive rows with a model unless
allowed by your policy. No row-data sharing occurs simply by connecting.

## Supported changes

Models never supply executable SQL. The strict typed compiler supports:

- New tables, either in a verified existing user schema (`target_schema`) or a
  fresh server-chosen `mosh_<random>` namespace. Existing table names cannot be
  silently adopted. A fresh namespace uses CREATE SCHEMA without IF NOT EXISTS.
- Exactly one primary key per new table, restricted defaults, unique columns,
  within-plan foreign keys and bounded indexes. Foreign-key indexes are added.
- **Existing ordinary tables:** add nullable columns without defaults, primary
  keys, uniqueness or references; create indexes on inspected columns. These
  operations can preserve existing data without silently backfilling it.
- Types: uuid, text, integer, bigint, boolean, numeric(18,2), timestamp with time
  zone and jsonb. New-table defaults: generated UUID, current time and booleans.

There is no DROP/DELETE/UPDATE/INSERT, rename/type-change operation, arbitrary
expression, function, extension, role change, external foreign key, destructive
migration or data backfill support. Unsupported edits remain blocked, not
silently approximated. User identifiers are lowercase ASCII, 1–48 characters,
and quoted by Rust. Edits can target only inspected non-system ordinary tables.

Limits: up to 12 new tables, 24 columns/table, six declared indexes/table, 1–4
columns/index, and 12 additive existing-table operations per draft. Catalog
inspection is bounded to 128 schemas, 1,000 columns/constraints/indexes each and
200 KB serialized metadata; exceeding a bound blocks rather than pretending the
unread part is empty. Use a narrower-privilege role/branch for larger databases.

Transactions use a 15-second statement timeout, 2-second lock timeout and
`search_path=pg_catalog`; the execution future has a 90-second overall timeout.
Inspection/row sampling have their own read-only transactions and timeouts.
Drift detection is an additional guard, not a substitute for PostgreSQL locking:
a concurrent change after the check can still fail the transaction. A lost
COMMIT acknowledgement is **verification required**, never falsely promised as
success/rollback and never automatically replayed.

## Connection/security boundaries

- Use a dedicated least-privilege role on the intended Neon database/branch, with
  only the CONNECT/CREATE/USAGE/SELECT/ownership privileges actually needed for
  the approved operations. Do not unnecessarily use an owner/superuser account.
- URLs must be postgres/postgresql with username, password, database, `.neon.tech`
  host and default port 5432. Arbitrary libpq parameters/alternate hosts are
  rejected. Verified TLS/certificate/hostname checking is always enforced.
- SQLx cannot enforce SCRAM `channel_binding=require`; those URLs fail closed.
  Use a compatible client if required by policy. Only intentionally choose a
  verified-TLS-only URL if your policy permits it. `sslmode=require/verify-full`
  and `channel_binding=prefer/disable` are the supported URL parameters.
- By default URLs/passwords and per-run capabilities are process/tab-memory only,
  excluded from saved message interactions, general desk state, normal logs and model
  requests. Explicitly saved URLs are the sole exception: they live in the OS keyring,
  never in desk JSON files or browser storage. Interactions save only chat controls/purpose, run ID and SQL hash.
  The connection input is cleared on submit, close and Escape.
- Refreshing the tab loses its capability: reconnect privately rather than
  resurrect an execution approval from saved HTML. Successful reconnect replaces
  an idle old connection in that same chat, but not an in-flight operation.
- Capabilities expire after 30 minutes (renewed after SQL execution); a periodic cleanup physically closes
  expired idle pools. Maximum eight in-flight/active grants per desk process.
  Requests require matching browser-origin intent and, for tool operations,
  a random capability. Approval is consumed under a mutex before I/O.
- Read/plan/revoke/execute races fail closed; revocation is not an undo button for
  an already executing transaction. Closing the private input does not falsely
  claim to cancel an already authorized connection attempt. If that completes
  after close, its original chat records the connection; resume/disconnect there.
- These guards are not authentication for the entire local desk. Keep the machine,
  origin and network trusted; hostile same-origin code/processes have the user's
  resources. Credentials entered into the wrong application cannot be protected
  by this broker.

**Production is a review target, not a certification.** Application roles/RLS,
privacy/compliance, secret rotation, branching, backups/PITR, migrations, recovery,
capacity and workload testing remain project-specific work. Start on a test or
development branch and arrange recovery before production changes.

## Updating and verification

Update both the Rust brain (`server/`, new conversational role instructions) and
local desk (`mosh-desk/`), then restart with `make desk`. Old saved chats deserialize
without interaction metadata. Existing non-Neon chat, Arena Wall, streaming and
agent-download permission behavior remain separate.

```bash
cargo test --manifest-path mosh-desk/Cargo.toml
cargo build --release --manifest-path mosh-desk/Cargo.toml
python3 -m pip install 'psycopg[binary]==3.3.9'
NEON_TEST_ADMIN_URL='postgresql://test_user:test_password@127.0.0.1:5432/test_database' \
  python3 mosh-desk/tests/neon-flow.py
```

CI runs the real compiled desk against disposable PostgreSQL and an offline
planner/reviewer, never a user's Neon database. It checks consent/origin/capability,
natural chat entry, no DSN persistence, conversational replies, bounded opt-in row
sampling, real existing-table edits preserving rows, revisions/stale approvals,
production checks, exact SQL, concurrency/replay, drift blocking, revocation and
credential isolation. Compiler units reject destructive/unknown/uninspected edits.

The browser suites use explicit Neon API fixtures for both the template and
compiled UI. They check no DB launchers/wizard remain, a connection-only modal,
ordinary transcript planning/revisions, latest-only inline SQL approval, exact
hash/production consent, credential isolation, mobile layout and WCAG checks.
These tests do not prove a live Neon account connection.

Local PostgreSQL tests explicitly set `MOSH_NEON_ALLOW_LOCAL_TEST_DB=1` on their
child process, permitting loopback without TLS for that test only. Never enable
that flag on a real deployment. No live Neon credentials or account were used to
verify this feature.


## Saved connections (optional)

Expand **Saved connection options** in the private modal and explicitly check
**Save this connection securely for this chat**. The Rust desk uses the OS Secret
Service via `secret-tool` (normally Linux desktop `libsecret-tools`) with a
20-second timeout. The URL is passed on stdin, never command-line arguments.
This requires a trusted `secret-tool` executable on PATH and an unlocked desktop
keyring on the computer running mosh-desk. Headless servers, Windows/macOS without
this interface, and locked/missing keyrings **fail closed** with an actionable
error; no plaintext fallback or silent installation occurs. Connect without
saving if that backend is unavailable. This does not promise native Windows or
macOS keychain support.

After restart, tab refresh or expiry, reopen the private connection prompt in the
same chat, check **Use the saved connection instead of pasting**, and grant
connection/inspection consent again. Saved credentials are never returned to the
browser or model and never silently reconnect. New SQL always needs a fresh
approval. **Forget saved connection** removes the keyring item, but does not
revoke an already active connection; use **Disconnect database** separately.
Conversely, disconnecting or deleting a chat revokes live access but does not
remove its independently saved keyring entry: forget it before deleting the chat,
or remove the `Mosh Desk Neon connection` item using the OS keyring manager.
Saving/reuse/forget operations are checked for same-origin intent.

## Live work and code controls

The composer keeps a visible work signal through waiting, writing, backend
planning/review, execution and the final visual text tail. Schema inspection,
typed compilation and independent review update the same in-progress turn with
real phase information; no hidden chain-of-thought or invented commands are
shown. Green SQL success appears only after acknowledged COMMIT; uncertain
outcomes remain errors requiring verification. Draft-ready means **awaiting
approval**, not executed. Earlier reading positions and text selections remain
stable; **Live work below** / **Jump to latest** returns to the active turn.
Reduced motion disables shimmer/spinners and reveals text immediately; **Show
now** skips the presentation delay without dropping received content.

SQL fences (`sql`, `pgsql`, `postgres`, `postgresql`) have locally rendered syntax
colors in both themes. Every token remains HTML-escaped. **Copy code** and
**Download file** preserve exact source, including whitespace; SQL downloads use
`.sql`. **Copy approval text** only copies the confirmation string—it never fills
consent or executes SQL. Inline guidance explains what is missing before the
execution button enables.
