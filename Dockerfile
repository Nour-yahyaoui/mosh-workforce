# syntax=docker/dockerfile:1
##
# Mosh brain — container image.
#
# Four stages so a one-line code change does not recompile the dependency tree:
#   1. chef     — installs cargo-chef (dependency-aware build planner).
#   2. planner  — writes a recipe describing every manifest in the workspace.
#   3. builder  — cooks the dependency layers once, then compiles only the app.
#   4. runtime  — slim Debian with the binary, the registry and a non-root user.
#
# The UI is embedded in the executables, so no frontend build happens here.
##

# ---- 1. cargo-chef ----
FROM rust:stable-bookworm AS chef
RUN cargo install cargo-chef --locked
WORKDIR /build

# ---- 2. Recipe ----
# Only manifests are copied, so this layer is invalidated by a dependency change,
# not by a source edit.
FROM chef AS planner
COPY Cargo.toml ./
COPY apps/desk/Cargo.toml ./apps/desk/Cargo.toml
COPY crates/mosh-agent/Cargo.toml ./crates/mosh-agent/Cargo.toml
COPY crates/mosh-billing/Cargo.toml ./crates/mosh-billing/Cargo.toml
COPY crates/mosh-i18n/Cargo.toml ./crates/mosh-i18n/Cargo.toml
COPY crates/mosh-llm/Cargo.toml ./crates/mosh-llm/Cargo.toml
COPY crates/mosh-memory/Cargo.toml ./crates/mosh-memory/Cargo.toml
COPY crates/mosh-quota/Cargo.toml ./crates/mosh-quota/Cargo.toml
COPY crates/mosh-sandbox/Cargo.toml ./crates/mosh-sandbox/Cargo.toml
COPY crates/mosh-security/Cargo.toml ./crates/mosh-security/Cargo.toml
COPY crates/mosh-security-actix/Cargo.toml ./crates/mosh-security-actix/Cargo.toml
COPY crates/mosh-server/Cargo.toml ./crates/mosh-server/Cargo.toml
COPY crates/mosh-store/Cargo.toml ./crates/mosh-store/Cargo.toml
COPY crates/mosh-tools/Cargo.toml ./crates/mosh-tools/Cargo.toml
COPY crates/mosh-types/Cargo.toml ./crates/mosh-types/Cargo.toml
# cargo-chef needs a source file to exist for each target; stubs are replaced later.
RUN mkdir -p apps/desk/src crates/mosh-server/src \
    && for c in agent billing i18n llm memory quota sandbox security security-actix store tools types; do mkdir -p crates/mosh-$c/src; echo '' > crates/mosh-$c/src/lib.rs; done \
    && echo 'fn main() {}' > apps/desk/src/main.rs \
    && echo '' > apps/desk/src/lib.rs \
    && echo 'fn main() {}' > crates/mosh-server/src/main.rs \
    && cargo chef prepare --recipe-path recipe.json

# ---- 3. Build ----
FROM chef AS builder
COPY --from=planner /build/recipe.json ./recipe.json
# Dependency layers: cached until a manifest changes.
RUN cargo chef cook --release --recipe-path recipe.json -p mosh-brain
# Application sources: every rebuild starts here.
COPY shared/ ./shared/
COPY registry/ ./registry/
COPY apps/ ./apps/
COPY crates/ ./crates/
RUN cargo build --release -p mosh-brain

# ---- 4. Runtime ----
FROM debian:bookworm-slim AS runtime

# ca-certificates is required for the HTTPS calls (rustls).
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 mosh \
    && mkdir -p /app/files \
    && chown -R mosh:mosh /app

USER mosh
WORKDIR /app

COPY --from=builder /build/target/release/mosh-brain /usr/local/bin/mosh-brain
COPY --from=builder /build/registry /app/registry

EXPOSE 8080

ENV BIND=0.0.0.0 \
    PORT=8080 \
    FILES_DIR=/app/files \
    MOSH_REGISTRY_DIR=/app/registry \
    RUST_LOG=info

ENTRYPOINT ["mosh-brain"]
