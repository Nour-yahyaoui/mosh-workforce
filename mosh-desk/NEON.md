# Neon Database Architect

Open **Design a database** on Home, the database icon beside the active chat
composer, or **Open Neon database agent** under Agents. The dialog identifies the
chat whose context it uses; a connected session stays tied to that original chat.
The waving-hand greeting icon has been removed; the personalized greeting remains.

## User flow

1. **Purpose first:** testing, development, or production project. Opening the
   dialog does not connect, install anything, or call a model.
2. **Plug in:** paste a Neon PostgreSQL URL into the password field and explicitly
   grant connection/metadata permission. The green button opens a verified-TLS
   connection and reads database/schema/table/column/type metadata, not row data.
   It also activates the bundled local `/agents/neon_db/manifest.json` package.
   No GitHub download is performed. This does **not** grant execution permission.
3. **Plan and critique:** optionally describe the project. The local `/agents`
   broker attaches the selected chat's recent messages, saved memory and skills
   and calls the new `neon_db` brain role. It does not use other chats. The planner
   emits a typed schema; Rust validates it and compiles SQL. Mosh independently
   critiques strengths, risks and required changes. A rejected proposal and its
   review feed the next draft. At most three drafts run; unresolved issues or
   model/network/JSON failures leave execution blocked. There is no fake offline
   schema/reviewer approval.
4. **Approve the exact SQL:** read/copy the SQL and review, type `CREATE <schema>`,
   and check execution consent. Production additionally requires a risk-review
   acknowledgement. A SHA-256 digest binds approval to the current compiled SQL.
   Replanning invalidates the prior approval. No browser-supplied SQL is accepted.
5. **Execute and explain:** the Rust broker creates a fresh isolated schema in a
   transaction, then disconnects. The result and chat/local-memory audit show the
   summary, object counts, Mosh's final strengths/risks and **exact SQL executed**.
   A failed/interrupted commit acknowledgement is labelled **verification required**,
   not success or a guaranteed rollback. That approval cannot be replayed.

Close/Escape hides the dialog but does not pretend to revoke a live session or
undo execution. Reopen it in the same tab to **Disconnect & revoke access**.
Refreshing loses the tab's capability; server access expires after 30 minutes,
and idle expired sessions are physically closed by the periodic cleanup worker.
An already executing bounded transaction is not undone by closing the dialog.

## Credentials and permissions

- Enter the connection string **only in the agent's private connection field**,
  not in chat. No user connection string is committed to this repository.
- The URL/password is not returned by the API, written to chat/artifacts/storage,
  or sent to the planner. DB URLs appearing in reference chat/memory/skills are
  redacted before model calls. This is not a general-purpose arbitrary-secret
  detector: do not place unrelated credentials in chat or skills.
- URLs must use `postgres`/`postgresql`, a username/password/database, a
  `*.neon.tech` hostname, and default PostgreSQL port 5432. TLS certificate and
  hostname verification is always enforced, even for `sslmode=require` URLs.
- The SQLx connector does **not** implement required SCRAM channel binding.
  `channel_binding=require` therefore **fails closed**, not silently downgraded.
  Use a compatible client if your policy requires channel binding. Only choose
  a TLS-only Neon URL deliberately if your policy permits it. `sslmode=disable`,
  arbitrary libpq options, alternative host parameters and non-Neon hosts are
  rejected. `channel_binding=prefer/disable` is accepted with verified TLS.
- Use a dedicated role with only CONNECT and schema-creation privileges on the
  intended database/branch. Never use an owner/superuser credential unnecessarily.
  The workflow does not modify database users or grant itself more privileges.
- Capabilities and connection pools are memory-only and expire in 30 minutes.
  There are at most eight in-flight/active grants per desk process. Routes require
  same-origin browser intent plus an unguessable per-run capability after grant;
  these values are not included in general desk state or logs.
- This is an additional guard for the Neon workflow, not a replacement for securing
  the whole local desk. Keep it on a trusted machine/network. A hostile process or
  script running as the same local user/origin can access that user's resources.

## SQL scope and production limitations

The model cannot return arbitrary executable SQL. Its strict schema JSON allows
1–12 tables, up to 24 columns/table, one primary key per table, optional unique
columns, within-plan foreign keys and bounded indexes. Types are uuid, text,
integer, bigint, boolean, numeric(18,2), timestamp with time zone and jsonb.
Defaults are restricted to generated UUIDs, current timestamps and booleans.
Identifiers are constrained and quoted. Foreign-key indexes are added as needed.

The server compiles only CREATE SCHEMA, CREATE TABLE, in-namespace ADD FOREIGN KEY,
and CREATE INDEX. No DROP/DELETE, data updates/inserts, arbitrary expressions,
functions, extensions, role changes, external references or destructive migrations
are supported. Every run uses a newly generated `mosh_<random>` namespace, never
`IF NOT EXISTS` to adopt existing objects. Existing tables are not modified.
Transaction settings include a 15-second statement timeout, 2-second lock timeout
and `search_path=pg_catalog`; the execution future has a 90-second overall timeout.

**Production is a review target, not a certification.** Application roles/RLS
policies, secret rotation, branching, backups/PITR, migrations, privacy/compliance,
capacity and workload testing remain project-specific work. These are disclosed
in the UI and review; this first version does not provision them automatically.
Use a test/development Neon branch first, review the generated SQL, and arrange
an appropriate recovery plan before touching a production project.

## Deployment and verification

Both components must be updated: `server/` contains the new brain role and
`mosh-desk/` contains the local broker, DB connector and embedded UI. Start the
updated desk with `make desk`. An older brain without `neon_db` fails closed.

Browser tests exercise the UI against explicit Neon API fixtures, including the
first-question gate, green permission flow, review history, SQL preview, typed
approval, production acknowledgement, mobile layout and WCAG checks. They run
against both the embedded fixture and the compiled Rust UI. Those mocked UI tests
do not prove connectivity to a live Neon account.

The separate real-binary integration test uses a disposable PostgreSQL role/schema
and an offline planner/reviewer. It checks consent/origin/capability gates,
revision, memory use, actual DDL, exact SQL/hash approvals, production checks,
concurrent/replayed execution, failure boundaries, revocation and secret redaction.
CI uses its Postgres service, never a user's Neon database:

```bash
cargo test --manifest-path mosh-desk/Cargo.toml
cargo build --release --manifest-path mosh-desk/Cargo.toml
python3 -m pip install 'psycopg[binary]==3.2.6'
NEON_TEST_ADMIN_URL='postgresql://test_user:test_password@127.0.0.1:5432/test_database' \
  python3 mosh-desk/tests/neon-flow.py
```

The test launches a child desk with `MOSH_NEON_ALLOW_LOCAL_TEST_DB=1`, which permits
loopback PostgreSQL without TLS for this **local test only**. Do not set that flag
on a real deployment. Integration cleanup drops only its own random schemas/role.
SQLx unit tests also check identifier/default/reference restrictions and DB URL
validation without making any network calls. No live Neon account is required
for CI, and no live Neon account has been verified by these tests.
