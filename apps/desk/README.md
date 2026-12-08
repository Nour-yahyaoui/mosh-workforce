# mosh-desk

## GitHub sign-in and private accounts

Both services default to GitHub-only account authentication. Configure the OAuth
App and trusted desk callback before starting; account mode requires PostgreSQL.
Chats, memory, files and local agents are isolated per account. Existing shared
data is not automatically imported. See [AUTH.md](../../AUTH.md) for setup, logout, migration
and explicitly unsafe offline-development mode. No password registration is used.


A Rust-served, command-first AI workspace. One layout, two monochrome themes.

## Code output

Fenced TypeScript (`ts`, `typescript`, `tsx`) and Rust (`rs`, `rust`) code uses
local, display-only syntax highlighting in both themes, including streamed partial
blocks. Copy/download retains the displayed source; TS/TSX/Rust downloads use
`.ts`/`.tsx`/`.rs`. This is a lightweight lexer, not compilation or execution.
SQL highlighting remains available; unsupported languages render as escaped text.

## Project folder foundation

Select a chat, open **Files** (via **Open project**), then choose **Create project
folder** and confirm. Merely opening Files or rejecting confirmation creates
nothing. This allocates one managed folder under `<desk-data>/projects/<uuid>`
(account mode: `<desk-data>/accounts/<account-id>/projects/<uuid>`), with a durable
`workspace_id` on the chat. Existing artifacts are not moved into this folder.

This step does **not** provide a file tree, file editing, shell execution, Next.js
setup, previews, or `.env` credentials yet. Arbitrary existing-folder attachment
is not supported. The hosted brain denies project-folder access through the API.
Directories with symlinks, redirected paths, or invalid IDs fail closed; a missing
bound folder is not silently recreated. These checks are not an OS sandbox and
cannot defend against a hostile process modifying the filesystem as the same OS
user. Deleting a chat retains its project folder to avoid silently losing work;
keep a backup and remove retained folders manually when appropriate.

## Run

```bash
# From the repository root. Requires stable Rust.
make desk
```

Open `http://localhost:3000`. To use a local brain instead of the default remote brain:

```bash
# Terminal 1
make server
# Terminal 2
MOSH_BRAIN_URL=http://127.0.0.1:8080 make desk
```

The production interface is embedded in `src/ui.rs`; it needs **no Node.js, TypeScript, frontend compilation, or external CDN**. The older Next.js prototype in `console/` is not this application.

## Still seeing the old teal dashboard?

The monochrome workspace is compiled **inside the Rust executable**. Updating the
source or refreshing a tab does not replace a running process or a downloaded binary.

1. Stop the old desk with **Ctrl+C in the terminal that started it**.
2. Update your local checkout to the latest merged code, then run `make desk`
   from that checkout. If you normally launch a downloaded executable, replace it
   with the rebuilt executable; do not keep launching the older download.
3. Open `http://localhost:3000` again. Settings → **About this build** must show
   **Monochrome workspace v2**, a UI fingerprint, and a source revision.

You can identify the actual process without opening the UI:

```bash
curl http://localhost:3000/api/desk/build
cargo run --manifest-path apps/desk/Cargo.toml -- --version
```

The API should report `design: "monochrome-workspace-v2"`; its `ui_fingerprint`
should match the binary's `--version` output. A missing endpoint or a different
fingerprint means you are reaching an older/different executable. The JSON also
reports the running executable's path. The source revision identifies the checkout
at build time; the fingerprint identifies the embedded UI, including local edits.

A second launch now refuses an occupied port **before modifying workspace data**
and gives restart instructions rather than implying that the new UI started.
It never kills the existing process automatically. For a side-by-side check, use
`MOSH_DESK_PORT=3001 make desk` and open `http://localhost:3001`.
Newly served workspace HTML and build metadata are marked `no-store`.
**Do not delete your data, chats, memory, skills, or agents to update the interface.**

## Arena Wall — manual provider bridge

Open the wall/grid button beside the composer or type `/start-wall`. Pair the
current chat, explicitly choose any context to share, and send a hard prompt.
An authorized operator can fetch it when you say **“check the wall”** in Arena,
then submit one matched answer back to the original chat. No provider fallback,
agent execution or tool permission is implied. This is a manual HTTPS/polling
bridge, not an always-on Arena server. See [WALL.md](WALL.md) for the required
environment keys, private worker bundle, network-access constraints and tests.

## Neon database conversations

Ask **“Create a Neon database for my project”** or **“Edit my Neon database”** in
chat (or use `/neon`). Mosh asks the purpose, then offers a private connection
button/input. Inspection, follow-up questions, schema edits, review and exact-SQL
approval happen in the transcript through the normal composer—not a wizard.
Row samples require separate explicit read/share consent. Existing-table edits
are additive and validated against the inspected catalog. See [NEON.md](NEON.md)
for supported edits, credentials/TLS, permissions, drift detection and tests.

## Workspace

- **Home:** geometric M, personalized greeting, and a single command input. Use the sparkle to attach skill files or drop them onto the composer. Enter sends; Shift+Enter inserts a line break.
- **Create agent:** choose a catalog specialist, review its description, then explicitly approve the GitHub download. Opening or dismissing the picker does not install anything. Build tasks still use the brain-selected multi-agent plan and its separate approval flow.
- **Run a tool:** choose a real brain tool and provide its JSON arguments.
- **Open project:** browse existing workspace artifacts, uploaded skills, and brain files. This is not unrestricted access to your machine's filesystem.
- **Conversation:** the transcript starts at the top edge and fills the available screen height and scrolls independently. The compact composer stays at the bottom, grows with multiline drafts, and leaves room for reading on desktop and mobile. Streaming follows the newest text only while you are already near the bottom.
- **Markdown and copying:** model replies render headings, nested/ordered lists, tables, block quotes, links, inline code, and fenced or indented code. Code blocks have a language header and **Copy code**; each response has **Copy response** (original Markdown), and sent messages have **Copy message**. Copy preserves code whitespace and reports failures honestly, with a fallback for insecure LAN origins/denied clipboard permission. Raw HTML is displayed as text, unsafe link protocols are rejected, and model images do not trigger external requests. The parser is vendored with its license; there is no CDN dependency.
- **Chat history:** use the history control in the left rail (or the mobile bottom navigation). The left-side panel shows the current title in full with wrapping, local-memory metadata, and chat history; none of these reserve a header row over the transcript. New chats start with isolated local memory; existing chats remain accessible without crowding Home.
- **Agents / Activity:** the narrow desktop rail or mobile bottom navigation. Usage is under Activity and Settings.
- **Settings:** GitHub account/sign-out, appearance, and workspace features. Manual brain URL, display name and token settings are available only in explicitly opted-out development mode.

## Streaming designed for reading

The Rust-served UI reads the response at full network speed, keeps every received
character, and independently paces the visible Markdown reveal. The default is
**Calm** (approximately 60 Unicode characters/second); **Balanced** is about 120,
and **Instant** displays text as it arrives. Choose in **Settings → Response
streaming**; the preference is stored on this device as `mosh-desk-stream-speed`.
The provider's generation speed, token limits, server SSE, and saved reply are not
artificially slowed by this presentation preference.

A growing backlog catches up, and the reveal tail is bounded to about four seconds
after generation completes under normal foreground scheduling. **Show now** skips
animation for the current reply, including subsequent chunks. **Jump to latest**
returns to the bottom without fighting someone reading earlier text. The toolbar
distinguishes generation from finishing the visual reveal. Reduced-motion devices
and background tabs show received text immediately. A hidden tab flushes pending
presentation so background timer throttling cannot hold a reply indefinitely.

Rendering reconciles changed turns instead of replacing the complete transcript
per event. Earlier DOM nodes, reading position, code-block horizontal offsets,
and selected response text are retained; a selected turn catches up when its
selection is released. UTF-8 fragmentation, CRLF frames, heartbeats, and a final
terminal event without a blank delimiter are supported. EOF and upstream errors
preserve partial content and remain errors, never false success. This is still a
server-backed response, not a client-side model or a new agent execution engine.

The quiet top-right connection action uses an aligned SVG **refresh icon**, not a
dropdown glyph. Its dot, label, and icon share a centerline and a fixed-width pill.
A refresh retains the last known state, prevents overlapping checks, times out,
and treats non-success HTTP responses as Offline. It is a connectivity check,
not a guarantee that a model has remaining quota.

## Themes and accessibility

Dark (`#050505`) and light (`#ffffff`) share a single DOM and centralized CSS tokens. Settings offers **Light**, **Dark**, and **System**. The preference is stored under `mosh-desk-theme` in browser local storage; without a preference the workspace follows the device. Switching themes does not navigate, clear chat drafts, or remove attached skills.

Navigation has accessible names, hover/focus tooltips, current-page states, and keyboard focus indicators. The chat drawer is inert while closed, traps focus while open, and closes with Escape. Agent selection uses a native modal dialog. Reduced-motion preferences disable transitions and animations. The waving-hand character uses the device's emoji font.

## Verification

```bash
cd mosh-desk && cargo test
```

Optional **Linux** browser tests (Node 22+; test-only dependencies):

```bash
# From the repository root
npm install --prefix .cache/ui-tests --no-audit --no-fund \
  playwright-core@1.65.2 @sparticuz/chromium@158.0.1 \
  lucide-static@1.88.0 axe-core@4.14.1
node apps/desk/tests/ui-browser.mjs
```

These tests extract the Rust-embedded HTML/CSS/JavaScript and exercise it in Chromium against **explicit fixture APIs**, not a live brain. They check themes, persistence, system preference, responsive layout, accessibility, utility actions, chat/history, skills, and download confirmation. Optional screenshots and dependencies stay under ignored `.cache/`. Rust integration tests separately cover the real backend.

The additional live-browser check builds and launches the **actual Rust executable**,
compares HTTP `/` to that executable's `--export-ui` output, and verifies build
identity, no-cache headers, occupied-port diagnostics, identical light/dark geometry,
persisted appearance, mobile layout, real skill storage, and chat forwarding. Shared
conversation regressions additionally check compact/growing input geometry,
full-height reading space, safe Markdown, exact code/response clipboard contents,
clipboard fallback/failure feedback, unfinished fences, and scroll preservation. Additional shared presentation regressions verify the
header-free layout, full title in the left panel, mobile history/focus return,
status alignment/refresh behavior, paced vs received text, stable earlier DOM,
selected-text retention, Show now, bounded visual tail, Unicode/CRLF/EOF handling,
and saved speed preference:

```bash
cargo build --release --manifest-path apps/desk/Cargo.toml
node apps/desk/tests/ui-live.mjs
```

Only the upstream brain/model is replaced by a local offline test server; the UI,
HTTP handlers, SSE forwarding, and storage are real Rust code. These checks run in
CI after the release build and upload actual light/dark desktop/mobile screenshots
as the `rust-workspace-screenshots` artifact. They do not prove a user's existing
local process has been replaced or test a live language model.

To inspect the design without Rust:

```bash
node apps/desk/tests/ui-fixture.mjs --preview
```

This design-only preview binds to `0.0.0.0:3000`, uses sample data, and visibly identifies itself as a preview. It does **not** execute agents or call a real model. Use `make desk` for the real workspace.

Neon sessions stay connected after execution for follow-up chat edits (fresh SQL
approval is always required). The private prompt optionally saves/reuses a URL
through an unlocked OS Secret Service keyring and `secret-tool`; unavailable
keyrings fail closed, never to plaintext. See [NEON.md](NEON.md) for platform limits,
forget/disconnect behavior, live progress, SQL colors and exact-source downloads.
