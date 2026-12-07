# Mosh — local run helpers
#
# `mosh-desk` (pure Rust, zero TypeScript) defaults to the public Render
# `mosh-brain` instance (https://mosh-workforce.onrender.com), so `make desk`
# works out of the box. To run everything locally, start `make server` (:8080)
# and point `MOSH_BRAIN_URL=http://127.0.0.1:8080 make desk` (:3000).

.PHONY: desk mosh-desk server build test clean

# Build + run `mosh-desk` (Rust local console + `/agents` gateway on :3000).
desk:
	cd mosh-desk && cargo run

mosh-desk: desk

# Build + run `mosh-brain` (Rust leader brain server on :8080).
server:
	cd server && cargo run

# Release build of both Rust crates (`mosh-brain` and `mosh-desk`).
build:
	cd server && cargo build --release
	cd mosh-desk && cargo build --release

# Run Rust test suites.
test:
	cd server && cargo test
	cd mosh-desk && cargo test

clean:
	cd server && cargo clean
	cd mosh-desk && cargo clean
