//! The brain's configuration of the shared request boundary.
//!
//! The middleware, the preflight answer and the refused-request shape live in
//! `mosh-security-actix` so the desk cannot drift from the brain. What belongs here is only what
//! is specific to this server: which route spends money, and which headers its clients send.

use mosh_security::headers::Scripts;

pub use mosh_security_actix::{apply, Boundary, PathLimits};

/// Request headers the brain's clients send. `authorization` carries the bearer token; the
/// `x-mosh-` headers identify the account and visitor a grant belongs to.
pub const ALLOWED_HEADERS: &str =
    "authorization, content-type, x-mosh-account, x-mosh-visitor, x-mosh-neon-intent";

/// The only route that calls a model and spends a daily grant.
///
/// Patterns are matched by [`PathLimits`], so a future `/api/chat/{id}` would still count.
pub const LIMITED: &[&str] = &["/api/chat"];

/// Build the boundary from the environment, refusing an unsafe start.
///
/// A public bind with authentication switched off, or a plaintext remote origin, is refused here
/// rather than served (ADR 0009).
pub fn from_env() -> std::io::Result<Boundary> {
    let runtime = mosh_security::Runtime::from_env(|name| std::env::var(name).ok())
        .map_err(std::io::Error::other)?;
    let limiter = mosh_security::RateLimit::from_env(|name| std::env::var(name).ok())
        .map_err(std::io::Error::other)?;
    for warning in runtime.warnings() {
        log::warn!("{warning}");
    }
    if limiter.limit().is_none() {
        log::warn!("MOSH_CHAT_RATE_LIMIT=off — POST /api/chat is unthrottled by client");
    }
    let chat_limit = limiter
        .limit()
        .map(|limit| format!("{} per {}s", limit.requests, limit.window.as_secs()))
        .unwrap_or_else(|| "off".to_string());
    log::info!(
        "Security boundary — profile {}, {} allowed origin(s), chat limit {}",
        runtime.profile,
        runtime.origins.origins().len(),
        chat_limit
    );
    Ok(Boundary {
        runtime,
        limiter: std::sync::Mutex::new(limiter),
        // The brain renders the desk's workspace page, which is one inline script.
        scripts: Scripts::Inline,
        limited: PathLimits::new(LIMITED),
        allowed_headers: ALLOWED_HEADERS,
    })
}
