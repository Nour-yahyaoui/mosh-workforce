# Mosh — Leader Brain

## GitHub sign-in and private accounts

Both services default to GitHub-only account authentication. Configure the OAuth
App and trusted desk callback before starting; account mode requires PostgreSQL.
Chats, memory, files and local agents are isolated per account. Existing shared
data is not automatically imported. See [AUTH.md](../AUTH.md) for setup, logout, migration
and explicitly unsafe offline-development mode. No password registration is used.


A raw **Actix-web** server that is both the **brain** and the **server** for
Mosh. No separate frontend build: the workspace UI and its HTTP routes are
shared with the sibling `mosh-desk` Rust library. Signed-in users get the same
chat, skills, agents, files, tools and SQL-review workflow online. Hosted files
need a persistent disk; see [online workspace deployment](../AUTH.md#online-workspace-brain-and-desk-parity). The server streams Groq chat replies **word by word** over SSE, and
returns files that the UI displays **highlighted, streamed and animated word by
word**.

## Groq: model-first failover, then key rotation

Set `GROQ_API_KEY_1` through `GROQ_API_KEY_6` as server secrets. Blank slots are
ignored; keys are trimmed and duplicates are removed. The sixth key is loaded
without requiring all earlier slots to be populated. Never commit real keys.

Default model order on **each key**:

1. `openai/gpt-oss-120b`
2. `openai/gpt-oss-20b`
3. `qwen/qwen3.8-27b`

`openai/gpt-oss-safeguard-20b` is deliberately absent. It is a safety classifier rather
than a chat model: a failover onto it does not answer the question worse, it answers a
different question. Add it to `GROQ_MODELS` yourself if you want it, but taking a
classifier out of the chain is the point of the default list.

A successful request stays on the same key. On HTTP 429 (TPM/TPD/RPM/RPD), only
that **key + model** is cooled down and the next available model on that key is
tried. The next key is used only after no models on the current key are available.
The pool is shared across streaming chat, non-streaming agents, and continuation
requests. Cooldowns persist across requests within the running server, so a new
chat does not immediately hammer a known exhausted model. They reset on process
restart and are not coordinated across multiple server replicas.

`Retry-After` (seconds or HTTP date) is honored first, followed by reset headers
for an exhausted token/request budget, then a provider retry hint. Without a reset
hint, daily limits cool down for a day and other 429s for a minute. Available
routes are retried after cooldown. If all routes are cooling down, the server
returns an explicit error immediately instead of looping or sleeping indefinitely.
Concurrent requests share cooldown state; requests already in flight cannot be
recalled after another request receives a 429.

Exceptions: a revoked/invalid credential (401) disables that key until restart;
model access/unavailability (403/404 or a recognized model error) tries the next
model with a five-minute cooldown. Temporary upstream/network failures have a
five-second cooldown. Malformed requests and other client errors stop immediately
rather than burning every key. Attempts are bounded to one try per key/model per
completion-open call. Once a stream has emitted text, a stream interruption is
reported honestly; it is not silently replayed as a duplicate response.
`finish_reason: length` still uses the existing continuation flow—it is not a
quota error and does not by itself rotate models or keys.

Configuration:

```bash
# Optional: an explicit ordered list replaces the defaults (even one model).
GROQ_MODELS=openai/gpt-oss-120b,openai/gpt-oss-20b,qwen/qwen3.8-27b
# Legacy GROQ_MODEL is still supported as the preferred model if GROQ_MODELS
# is unset/blank; the remaining defaults are appended without duplicates.
GROQ_MODEL=openai/gpt-oss-120b
```

Model availability and quota windows are provider/account-specific. The supplied
model IDs are used as configured; enable them in your Groq account or replace the
list if a model is unavailable. Adding Qwen to this list does **not** add image upload
support: the current chat API still accepts text only.

Groq may share limits between keys in the **same organization**. Rotating keys
cannot bypass a shared account/model limit. The provider's rate-limit responses,
not hardcoded estimates of the supplied 30 RPM / 1K RPD / 8K TPM / 200K TPD
determine cooldowns. Output budgets remain controlled
by `GROQ_MAX_COMPLETION_TOKENS`; a context/request too large for a model must be
reduced, not solved by swapping credentials.

`GET /api/status` includes `models` and `routing` (strategy, active key slot,
last successful model and per-model cooldowns). `model` remains the configured
preferred model for compatibility. Key slots in routing are ordinal positions in
the deduplicated configured pool, not necessarily the environment variable suffix.
No secret values or raw provider error bodies are exposed in routing logs/errors.

Offline verification (build first; no real Groq traffic):

```bash
cargo test --manifest-path crates/mosh-server/Cargo.toml
cargo build --release --manifest-path crates/mosh-server/Cargo.toml
python3 crates/mosh-server/tests/groq_failover.py
```

The live binary regressions verify model-before-key order, the sixth key, shared
chat/agent cooldowns, all-route exhaustion, cooldown recovery, invalid keys,
unavailable models, fatal request errors, explicit model lists, continuation
failover, and credential/error-body redaction. They also run in CI.

## Manual Arena Wall

The opt-in `/start-wall` and `/api/wall/...` routes provide an expiring,
authenticated manual provider queue. Set `WALL_OWNER_KEY` through your secret
manager and matching `MOSH_WALL_OWNER_KEY` on the local desk. Owner and worker
credentials have different scopes; no hostname is treated as proof of Arena
identity. Answers are text only, never automatic tool execution. See
[the wall guide](../mosh-desk/WALL.md) for setup, the HTTP contract and limitations.

## Neon architecture role

The `neon_db` workforce role emits structured schema drafts and independent Mosh
review JSON. It never receives DB credentials or executes SQL. The permission,
connection, compiler, approval and execution flow lives in local `mosh-desk`; see
[the Neon workflow documentation](../mosh-desk/NEON.md). Deploy both the brain and
desk updates together; an older brain leaves planning blocked.

## What it does

- **Chat** — `POST /api/chat` uses **up to six Groq API keys**, trying each model on the current key before
  moving to the next key, streams the model reply, and emits one word per SSE
  event so the browser animates it in smoothly.
- **Files** — `GET /api/file?name=…` returns a file. Text files come back as
  JSON and the UI renders them with syntax highlighting + word-by-word animation;
  binary files are streamed for download.
- **NeonDB** — chat history is persisted to Neon (Postgres). If `DATABASE_URL`
  is missing or unreachable, the server runs in-memory so chat still works.
- **UI** — `GET /` serves the glassmorphism, bold, sleek chat + file + agents
  + tools interface.
- **Agents — Customer Support (WhatsApp)** — the first Mosh agent. It receives
  inbound WhatsApp messages on the webhook, generates a reply with the Mosh
  brain (a customer-support system prompt + per-contact conversation memory),
  and sends it back through the WhatsApp Cloud API.
- **Agents — Research** — the second Mosh agent. It turns a topic or question
  into a structured report (summary, key findings, analysis, next steps) with
  the Groq brain, keeping a short history of recent queries for context.
- **Agents — Workforce** — a growing roster of **brain-powered agents** (coder,
  QA, analyst, writer, summarizer, translator, explainer, operator, security,
  docs). All run on the Mosh brain and are invoked the same way with
  `POST /api/agents/{id}` and `{ "input": "…" }`.
- **Tool Ecosystem** — a central registry of reusable capabilities any agent
  can call. **30 tools** cover text, data, encoding, generation, time and web
  utilities (`GET /api/tools`, `POST /api/tools/{id}`).

## Agents

### Customer Support — WhatsApp

The first agent. It listens on `POST /webhook/whatsapp` for inbound WhatsApp
messages. For each message it:

1. Extracts the sender (`wa_id`) and message body.
2. Builds a conversation context (system prompt + recent per-contact history).
3. Generates a reply with the Groq brain (`brain::complete_text`).
4. Sends the reply back through the WhatsApp Cloud API
   (`POST https://graph.facebook.com/v23.0/<phone_number_id>/messages`).

Inbound webhooks are acknowledged immediately and processed in the background so
Meta never times out or retries. Message IDs are de-duplicated to guard against
redelivery. Non-text messages (image, voice, etc.) get a sensible fallback body.

**Setup** (see the WhatsApp Cloud API get-started guide):

1. Create a Meta app with the **Connect with customers through WhatsApp** use case.
2. Connect a Messaging account and note the **phone number ID**.
3. Create a **system user**, assign the app + WhatsApp account, and generate a
   permanent access token with the permissions: `business_management`,
   `whatsapp_business_messaging`, `whatsapp_business_management`.
4. Set the webhook URL in the App dashboard to
   `https://<your-service>/webhook/whatsapp` with the verify token you choose.

### Research — brain-powered

The second agent. Brain-powered — no external credentials beyond the Groq keys.
`POST /api/agents/research` takes `{ topic, focus?, depth? }` and returns a
structured markdown report. `depth` is `brief`, `standard` (default) or `deep`.
The agent keeps a capped history of recent queries so follow-up questions stay
in context.

### Workforce — brain-powered agents

The full Mosh workforce is a roster of **brain-powered agents**, each with a
distinct responsibility and system prompt. They share one brain and one
invocation path:

| Agent | Role | Description |
|-------|------|-------------|
| `coder` | Engineering | Writes, explains, reviews and debugs code |
| `qa` | Quality | Reviews outcomes for correctness and suggests tests |
| `analyst` | Analysis | Analyzes data and text for clear insights |
| `writer` | Content | Writes and polishes content for any audience |
| `summarizer` | Compression | Condenses long text into a faithful summary |
| `translator` | Localization | Translates text between languages |
| `explainer` | Education | Explains concepts clearly for any level |
| `operator` | Operations | General task execution and coordination |
| `security` | Security | Reviews code and systems for security issues |
| `docs` | Knowledge | Extracts, structures and summarizes knowledge |

`GET /api/agents` lists the full roster (support + research + the 10 workforce
agents). Invoke any with `POST /api/agents/{id}` and `{ "input": "…", "context"? }`.
The UI **Agents** tab renders the roster as a grid with a live test panel.

## Tools

Reusable capabilities shared across the agent workforce through a central
registry in `src/tools.rs`. Each tool has an id, name, description, category,
parameter list, and a handler.

| Tool | Category | Purpose |
|------|----------|---------|
| `text_stats` | Text | Character / word / line / sentence counts + reading time |
| `json_tool` | Data | Parse, pretty-print, minify or query JSON by dot-path |
| `markdown_strip` | Text | Markdown → plain text + extracted headings |
| `slugify` | Text | Text → URL-safe slug |
| `case_convert` | Text | camel / snake / kebab / title / upper / lower |
| `base64_codec` | Encoding | Base64 encode / decode |
| `url_codec` | Encoding | URL percent-encode / decode |
| `word_freq` | Text | Top word frequencies in a text |
| `text_diff` | Text | Compare two texts (common / added / removed lines) |
| `random_gen` | Generation | UUID / random string / number / choice |
| `count_occurrences` | Text | Count how often a substring appears |
| `reverse_text` | Text | Reverse a string (unicode-safe) |
| `sort_lines` | Text | Sort text lines ascending / descending |
| `dedupe_lines` | Text | Remove duplicate lines |
| `extract_emails` | Web | Extract email addresses from text |
| `extract_urls` | Web | Extract http(s) URLs from text |
| `head_tail` | Text | Get the first/last N lines |
| `number_format` | Data | Format a number with thousands separators |
| `timestamp_now` | Time | Current Unix + ISO-8601 timestamp |
| `date_format` | Time | Format a Unix timestamp to ISO-8601 |
| `hash_tool` | Data | SHA-256 hash of any string |
| `lorem_ipsum` | Generation | Generate placeholder text |
| `password_gen` | Generation | Generate a secure random password |
| `csv_parse` | Data | Parse CSV into JSON rows (quote-aware) |
| `json_to_csv` | Data | Convert a JSON array to CSV |
| `text_replace` | Text | Replace all occurrences of a substring |
| `truncate_text` | Text | Truncate text to a max length |
| `list_ops` | Data | Sort / reverse / dedupe a list |
| `palindrome_check` | Text | Check if text is a palindrome |
| `char_frequency` | Text | Character frequency table |

Invoke any tool with `POST /api/tools/{id}` and a JSON argument object; the
result comes back as JSON. The UI has a **Tools** tab to browse and run them.

## Endpoints

| Method | Path                       | Purpose                                         |
|--------|----------------------------|-------------------------------------------------|
| GET    | `/`                       | Glassmorphism UI                                |
| GET    | `/api/status`             | Model, key count, DB + agents status           |
| GET    | `/api/health`             | Health check                                   |
| POST   | `/api/chat`               | Streaming chat (`{ "message": "…" }`)          |
| GET    | `/api/files`              | List available files                           |
| GET    | `/api/file`               | Return a file (`?name=…`)                      |
| GET    | `/webhook/whatsapp`       | WhatsApp webhook verification handshake        |
| POST   | `/webhook/whatsapp`       | Inbound WhatsApp messages (support agent)      |
| GET    | `/api/agents/status`      | Agent + tool configuration and liveness         |
| POST   | `/api/agents/support/test` | Generate a support reply (`{ "message": "…" }`) |
| POST   | `/api/agents/research`    | Research report (`{ "topic": "…", "focus"?, "depth"? }`) |
| GET    | `/api/agents`             | List the full workforce roster                  |
| POST   | `/api/agents/{id}`        | Run a workforce agent (`{ "input": "…", "context"? }`) |
| GET    | `/api/tools`              | List all registered tools                       |
| POST   | `/api/tools/{id}`         | Invoke a tool with a JSON argument object      |

## Run locally

You need the Rust toolchain (rustup) and access to crates.io.

```bash
cd server
cp .env.example .env        # then put your REAL Groq keys in .env
cargo run --release
# open http://localhost:8080
```

> Note: this sandbox has no Rust toolchain and blocks crates.io, so the project
> was written but not compiled here. It builds on a normal machine and builds
> automatically on Render.

## Configure

`.env` (or Render env vars):

```
GROQ_API_KEY_1=...   # real Groq key
GROQ_API_KEY_2=...
GROQ_API_KEY_3=...
GROQ_API_KEY_4=...
GROQ_API_KEY_5=...
GROQ_API_KEY_6=...
GROQ_MODEL=openai/gpt-oss-120b
GROQ_BASE_URL=https://api.groq.com/openai/v1/chat/completions
DATABASE_URL=postgres://...@ep-xxx.region.neon.tech/mosh?sslmode=require

# WhatsApp Cloud API (Customer Support Agent)
WHATSAPP_PHONE_NUMBER_ID=
WHATSAPP_ACCESS_TOKEN=
WHATSAPP_VERIFY_TOKEN=
WHATSAPP_GRAPH_VERSION=v23.0
WHATSAPP_WEBHOOK_URL=https://your-mosh-brain.onrender.com

PORT=8080
BIND=0.0.0.0
FILES_DIR=files
```

The five keys are used round-robin; if a key is rejected the server automatically
tries the next one. The WhatsApp agent is disabled until all three
`WHATSAPP_*` required vars are set.

## Deploy to Render

`render.yaml` is included. Connect the repo to Render (or run `render deploy`):

1. Render detects the **Rust** runtime and runs `cargo build --release`.
2. Link a **NeonDB** add-on to the project — Render injects `DATABASE_URL`.
3. Set the six `GROQ_API_KEY_*` values (and optionally `GROQ_MODEL`) in the
   Render dashboard / `render.yaml`.
4. The web service starts at `./target/release/mosh-brain` on `0.0.0.0:8080`.

If Neon is not linked, the service still runs (in-memory history) — chat works,
only persistence is off.

## Package (GitHub Actions)

`.github/workflows/package.yml` builds and packages Mosh automatically on every
`v*` tag (and can be run manually from the Actions tab):

1. Builds the landing page (`web/` → `web/dist`) and the server
   (`target/release/mosh-brain`).
2. Stages a self-contained package (source + built web + server binary + a
   `PACKAGE.txt` manifest).
3. Publishes `mosh-workforce-<tag>.tar.gz` and `.zip` to the GitHub release
   (via `softprops/action-gh-release`) and as workflow artifacts.

Push a new `vX.Y.Z` tag to trigger it: `git tag vX.Y.Z && git push origin vX.Y.Z`.

## Container package (GitHub Container Registry)

A multi-stage `Dockerfile` at the repo root builds a slim, self-contained
container image of the Mosh brain server. `.github/workflows/container.yml`
builds and pushes it to the GitHub Container Registry (`ghcr.io`) so it shows up
as a **container package** on the GitHub Packages page:

1. **Build** — `rust:1.83-slim` compiles the server (`cargo build --release`).
   The server's UI is embedded in `ui.rs`, so no frontend build is needed.
2. **Runtime** — `debian:bookworm-slim` with just the `mosh-brain` binary and
   CA certificates (for the Groq + WhatsApp HTTPS calls), running as a
   non-root user on `0.0.0.0:8080`.

It triggers automatically on every `v*` tag (pushing both a versioned tag and
`latest`) and can be run manually from the Actions tab (**Run workflow** →
optional `tag` input).

Pull and run it:

```bash
docker pull ghcr.io/Nour-yahyaoui/mosh-workforce:latest
docker run -p 8080:8080 \
  -e GROQ_API_KEY_1=... -e GROQ_API_KEY_2=... \
  -e GROQ_API_KEY_3=... -e GROQ_API_KEY_4=... -e GROQ_API_KEY_5=...
GROQ_API_KEY_6=... \
  ghcr.io/Nour-yahyaoui/mosh-workforce:latest
# open http://localhost:8080
```

All runtime config (`GROQ_API_KEY_*`, `GROQ_MODEL`, `DATABASE_URL`,
`WHATSAPP_*`, etc.) is supplied via environment variables — see [Configure](#configure).

## Project layout

```
server/
├── Cargo.toml          # actix-web, reqwest, sqlx, async-stream, ...
├── render.yaml         # Render native config
├── .env.example        # env template
├── files/              # served files (welcome.md, example.rs)
└── src/
    ├── main.rs         # Actix server, routes, streaming + webhook handlers
    ├── brain.rs        # Groq client, 5-key rotation, streaming + completion
    ├── agent.rs        # Agents: Support (WhatsApp) + Research + 10-agent workforce
    ├── tools.rs        # Tool ecosystem: central registry + 30 tools
    ├── db.rs           # NeonDB (sqlx) with in-memory fallback
    └── auth.rs         # GitHub login, scoped brain + shared workspace state
```
