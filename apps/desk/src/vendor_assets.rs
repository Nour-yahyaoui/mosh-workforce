//! Vendored browser libraries the desk serves to itself.
//!
//! One file, one reason: a library that would bloat every page is served from a route instead of
//! being embedded in the template. The path names the version, so a cached copy can never be the
//! wrong version, and the bytes are the pinned release in `src/vendor/`.
//!
//! This is not a general file server. Every path here is a constant compiled into the binary, so
//! there is no segment for a caller to craft.

use actix_web::{get, HttpResponse};

/// The one script the desk itself may load from the network: Mermaid, pinned.
///
/// Embedded into every page it would add 2.5 MB to a conversation that contains no diagram, so it
/// is served from here and fetched by the browser only when a reader presses Draw. It is the same
/// bytes as the pinned npm release, vendored in `src/vendor/` beside the Markdown parser.
pub const MERMAID_PATH: &str = "/api/desk/vendor/mermaid-11.4.1.min.js";

/// The vendored library, embedded at build time.
pub const MERMAID_SOURCE: &str = include_str!("vendor/mermaid-11.4.1.min.js");

/// `GET /api/desk/vendor/mermaid-11.4.1.min.js` — the diagram library, fetched on demand.
///
/// Public and unauthenticated on purpose: it is a pinned third-party file with no relation to any
/// conversation, and a cacheable one saves every reader a download. It is not a door into anything:
/// the path is a constant, so there is no segment to craft.
#[get("/api/desk/vendor/mermaid-11.4.1.min.js")]
pub async fn serve_mermaid() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/javascript; charset=utf-8")
        .insert_header(("X-Content-Type-Options", "nosniff"))
        // Pinned by path, so the bytes for that path never change: a year is honest.
        .insert_header(("Cache-Control", "public, max-age=31536000, immutable"))
        .body(MERMAID_SOURCE)
}

