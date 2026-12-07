# mosh-desk

A Rust-served, command-first AI workspace. One layout, two monochrome themes.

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

## Workspace

- **Home:** geometric M, personalized greeting, and a single command input. Use the sparkle to attach skill files or drop them onto the composer. Enter sends; Shift+Enter inserts a line break.
- **Create agent:** choose a catalog specialist, review its description, then explicitly approve the GitHub download. Opening or dismissing the picker does not install anything. Build tasks still use the brain-selected multi-agent plan and its separate approval flow.
- **Run a tool:** choose a real brain tool and provide its JSON arguments.
- **Open project:** browse existing workspace artifacts, uploaded skills, and brain files. This is not unrestricted access to your machine's filesystem.
- **Chat history:** open the top-left history control. New chats start with isolated local memory; existing chats remain accessible without crowding Home.
- **Agents / Activity:** the narrow desktop rail or mobile bottom navigation. Usage is under Activity and Settings.
- **Settings:** brain connection, display name, authentication token, appearance, and links to secondary workspace features.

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
node mosh-desk/tests/ui-browser.mjs
```

These tests extract the Rust-embedded HTML/CSS/JavaScript and exercise it in Chromium against **explicit fixture APIs**, not a live brain. They check themes, persistence, system preference, responsive layout, accessibility, utility actions, chat/history, skills, and download confirmation. Optional screenshots and dependencies stay under ignored `.cache/`. Rust integration/CI tests separately cover the real backend.

To inspect the design without Rust:

```bash
node mosh-desk/tests/ui-fixture.mjs --preview
```

This design-only preview binds to `0.0.0.0:3000`, uses sample data, and visibly identifies itself as a preview. It does **not** execute agents or call a real model. Use `make desk` for the real workspace.
