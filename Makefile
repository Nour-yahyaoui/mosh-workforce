# Mosh — local run helpers
#
# The console defaults to the public Render instance
# (https://mosh-workforce.onrender.com), so `make console` works with zero
# config. To run everything on your own machine, start the server with
# `make server`, then open the console and switch the Server URL in Settings
# to http://localhost:8080.

.PHONY: server console build install clean

# Build + run the Rust Mosh server (serves the API + embedded UI on :8080).
server:
	cd server && cargo run

# Build the Rust server without running it.
build:
	cd server && cargo build --release

# Install deps + run the Next.js console on :3000 (points at Render by default).
console:
	cd console && npm install && npm run dev

# Production build of the console.
install:
	cd console && npm install && npm run build

clean:
	cd server && cargo clean
	cd console && rm -rf .next node_modules
