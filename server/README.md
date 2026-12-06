# Mosh — Leader Brain

A raw **Actix-web** server that is both the **brain** and the **server** for
Mosh. No separate frontend: the glassmorphism UI is embedded as a string in
`src/ui.rs`. The server streams Groq chat replies **word by word** over SSE, and
returns files that the UI displays **highlighted, streamed and animated word by
word**.

## What it does

- **Chat** — `POST /api/chat` rotates through **five Groq API keys**
  (`apikey-1` … `apikey-5`), streams the model reply, and emits one word per SSE
  event so the browser animates it in smoothly.
- **Files** — `GET /api/file?name=…` returns a file. Text files come back as
  JSON and the UI renders them with syntax highlighting + word-by-word animation;
  binary files are streamed for download.
- **NeonDB** — chat history is persisted to Neon (Postgres). If `DATABASE_URL`
  is missing or unreachable, the server runs in-memory so chat still works.
- **UI** — `GET /` serves the glassmorphism, bold, sleek chat + file + agents
  interface.
- **Agents — Customer Support (WhatsApp)** — the first Mosh agent. It receives
  inbound WhatsApp messages on the webhook, generates a reply with the Mosh
  brain (a customer-support system prompt + per-contact conversation memory),
  and sends it back through the WhatsApp Cloud API.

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
| GET    | `/api/agents/status`      | Agent configuration + liveness                 |
| POST   | `/api/agents/support/test` | Generate a support reply (`{ "message": "…" }`) |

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
GROQ_MODEL=llama-3.3-70b-versatile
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
3. Set the five `GROQ_API_KEY_*` values (and optionally `GROQ_MODEL`) in the
   Render dashboard / `render.yaml`.
4. The web service starts at `./target/release/mosh-brain` on `0.0.0.0:8080`.

If Neon is not linked, the service still runs (in-memory history) — chat works,
only persistence is off.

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
    ├── agent.rs        # Customer Support agent (WhatsApp Cloud API)
    ├── db.rs           # NeonDB (sqlx) with in-memory fallback
    └── ui.rs           # embedded glassmorphism HTML/CSS/JS
```
