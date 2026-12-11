# Mosh — local run helpers
#
# `mosh-desk` (pure Rust, zero TypeScript) lives in `apps/desk`, the brain in
# `crates/mosh-server`. Both are members of one Cargo workspace at the repo root.
# To run everything locally, start `make server` (:8080) and point
# `MOSH_BRAIN_URL=http://127.0.0.1:8080 make desk` (:3000).

.PHONY: desk mosh-desk server build test clean workspace workspace-install

# Build + run `mosh-desk` (Rust local console + `/agents` gateway on :3000).
desk:
	cargo run -p mosh-desk

mosh-desk: desk

# Build + run `mosh-brain` (Rust leader brain server on :8080).
server:
	cargo run -p mosh-brain

# The workspace (Next.js, :3200) — the desk's surface.
#
# It talks to the desk through its own server-side proxy, because the desk refuses a write whose
# Origin is not its own. So the desk must be running first: `make desk` in another terminal.
# `MOSH_DESK_URL` overrides the address (default http://127.0.0.1:3000).
workspace-install:
	cd apps/workspace && npm install

workspace:
	cd apps/workspace && npm run dev

# Release build of both Rust crates (`mosh-brain` and `mosh-desk`).
build:
	cargo build --release --workspace

# Run Rust test suites.
test:
	cargo test --workspace

clean:
	cargo clean
