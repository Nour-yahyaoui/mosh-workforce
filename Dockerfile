# syntax=docker/dockerfile:1
##
# Mosh brain — container image.
#
# Multi-stage build:
#   1. builder  — compiles the Actix-web Rust server (mosh-brain) in release mode.
#   2. runtime  — a slim Debian image with just the binary + CA certificates.
#
# The server is self-contained (its glassmorphism UI is embedded in ui.rs),
# so no frontend build is required inside the container.
##

# ---- Build stage ----
FROM rust:stable-bookworm AS builder

WORKDIR /build

# Copy the server crate and build it.
COPY server/ ./server/
COPY shared/ ./shared/
RUN cd server && cargo build --release

# ---- Runtime stage ----
FROM debian:bookworm-slim

# ca-certificates is required for the Groq + WhatsApp HTTPS calls (rustls).
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 mosh \
    && mkdir -p /app/files \
    && chown -R mosh:mosh /app

USER mosh
WORKDIR /app

COPY --from=builder /build/server/target/release/mosh-brain /usr/local/bin/mosh-brain

# The server serves its embedded UI + API on this port.
EXPOSE 8080

ENV BIND=0.0.0.0 \
    PORT=8080 \
    FILES_DIR=/app/files \
    RUST_LOG=info

ENTRYPOINT ["mosh-brain"]
