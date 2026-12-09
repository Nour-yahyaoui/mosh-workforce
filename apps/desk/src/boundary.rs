//! The desk's configuration of the shared request boundary.
//!
//! The middleware itself lives in `mosh-security-actix`, the same one the brain uses. What is
//! specific to the desk is written down here and nowhere else: which routes spend money, and
//! which headers its own page sends.
//!
//! The desk is the process that renders the interface, so it needs one thing the brain does not:
//! a `connect-src` that names the brain when the brain lives on another origin, because the
//! browser fetches it directly for the health pill and the provider list.

use mosh_security::headers::Scripts;

pub use mosh_security_actix::{apply, Boundary};

/// Headers the desk's page sends. There is no `authorization`: the browser never holds a brain
/// token — every brain call is made by this server, not by the page (see `auth.rs`).
pub const ALLOWED_HEADERS: &str = "content-type, x-mosh-neon-intent";

/// The routes that spend money or reach a provider, and are therefore rate limited per client.
pub const LIMITED: &[&str] = &[
    "/api/desk/chats/{id}/send",
    "/api/desk/chats/{id}/stream",
    "/api/desk/runs/{id}/execute",
];

/// Build the boundary from the environment, refusing an unsafe start.
///
/// The desk derives its profile from `MOSH_DESK_BIND`, defaulting to `127.0.0.1` because a desk
/// is a local application: `0.0.0.0` has to be asked for. `MOSH_AUTH_DISABLED` behaves as it does
/// in the brain — legal on loopback, refused on a reachable bind.
pub fn from_env() -> std::io::Result<Boundary> {
    let bind = std::env::var("MOSH_DESK_BIND").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("MOSH_DESK_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000);
    let runtime = mosh_security::Runtime::declare(mosh_security::profile::Declaration {
        bind,
        port,
        auth_disabled: std::env::var("MOSH_AUTH_DISABLED").as_deref() == Ok("1"),
        origins: mosh_security::Origins::from_env(
            std::env::var("MOSH_ALLOWED_ORIGINS").ok().as_deref(),
        ),
        trusted_proxy: std::env::var("MOSH_BEHIND_PROXY").as_deref() == Ok("1"),
    })
    .map_err(std::io::Error::other)?;
    let limiter = mosh_security::RateLimit::from_env(|name| std::env::var(name).ok())
        .map_err(std::io::Error::other)?;
    for warning in runtime.warnings() {
        log::warn!("{warning}");
    }
    if limiter.limit().is_none() {
        log::warn!("MOSH_CHAT_RATE_LIMIT=off — the desk's spending routes are unthrottled");
    }
    log::info!(
        "Security boundary — profile {}, {} allowed origin(s), desk limit {:?}",
        runtime.profile,
        runtime.origins.origins().len(),
        limiter.limit().map(|limit| (limit.requests, limit.window.as_secs()))
    );
    Ok(Boundary {
        runtime,
        limiter: std::sync::Mutex::new(limiter),
        // The desk's page is one inline script, exactly like the brain's workspace page.
        scripts: Scripts::Inline,
        limited: LIMITED,
        allowed_headers: ALLOWED_HEADERS,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_desk_never_offers_a_wildcard_or_a_header_it_does_not_send() {
        assert!(!ALLOWED_HEADERS.contains('*'));
        // The page must never be told it may send a bearer token: it does not have one.
        assert!(!ALLOWED_HEADERS.contains("authorization"));
        assert!(!LIMITED.is_empty(), "a desk with no limited route has no limit at all");
    }

    #[test]
    fn a_desk_bind_of_loopback_is_local_and_all_zeros_is_not() {
        assert!(mosh_security::profile::is_loopback_bind("127.0.0.1"));
        assert!(!mosh_security::profile::is_loopback_bind("0.0.0.0"));
    }
}
