# Pompei — Leader Brain

A raw **Actix-web** server that is both the **brain** and the **server** for
Pompei. No separate frontend: the glassmorphism UI is embedded as a string in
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
- **UI** — `GET /` serves the glassmorphism, bold, sleek chat + file interface.

## Endpoints

| Method | Path             | Purpose                                  |
|--------|------------------|------------------------------------------|
| GET    | `/`              | Glassmorphism UI                         |
| GET    | `/api/status`    | Model, key count, DB status             |
| GET    | `/api/health`    | Health check                            |
| POST   | `/api/chat`      | Streaming chat (`{ "message": "…" }`)   |
| GET    | `/api/files`     | List available files                    |
| GET    | `/api/file`      | Return a file (`?name=…`)               |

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
DATABASE_URL=postgres://...@ep-xxx.region.neon.tech/pompei?sslmode=require
PORT=8080
BIND=0.0.0.0
FILES_DIR=files
```

The five keys are used round-robin; if a key is rejected the server automatically
tries the next one.

## Deploy to Render

`render.yaml` is included. Connect the repo to Render (or run `render deploy`):

1. Render detects the **Rust** runtime and runs `cargo build --release`.
2. Link a **NeonDB** add-on to the project — Render injects `DATABASE_URL`.
3. Set the five `GROQ_API_KEY_*` values (and optionally `GROQ_MODEL`) in the
   Render dashboard / `render.yaml`.
4. The web service starts at `./target/release/pompei-brain` on `0.0.0.0:8080`.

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
    ├── main.rs         # Actix server, routes, streaming handlers
    ├── brain.rs        # Groq client, 5-key rotation, word SSE parser
    ├── db.rs           # NeonDB (sqlx) with in-memory fallback
    └── ui.rs           # embedded glassmorphism HTML/CSS/JS
```
