//! The desk's configuration of the shared request boundary.
//!
//! The middleware itself lives in `mosh-security-actix`, the same one the brain uses. What is
//! specific to the desk is written down here and nowhere else: which routes spend money, and
//! which headers its own page sends.
//!
//! The desk is the process that renders the interface, so it needs one thing the brain does not:
//! a `connect-src` that names the brain when the brain lives on another origin, because the
//! browser fetches it directly for the health pill and the provider list.
//!
//! **Its own origin is always allowed.** The desk renders the page and then receives the page's
//! own POSTs, which carry an `Origin` header even though they are same-origin. An allow-list
//! that names only some other origin would refuse the desk its own writes.

use mosh_security::headers::Scripts;

pub use mosh_security_actix::{apply, Boundary, PathLimits};

/// The interface this desk listens on: loopback unless the operator asks for more.
///
/// `MOSH_DESK_BIND` is read once per process and this is the only reader. The same string opens
/// the socket and derives the security profile; a desk bound to every interface by default would
/// be a desk whose profile says "local" while the network can reach it.
pub fn configured_bind() -> String {
    std::env::var("MOSH_DESK_BIND")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "127.0.0.1".to_string())
}

/// The port this desk listens on, from `MOSH_DESK_PORT`, then `PORT`, then 3000.
pub fn configured_port() -> u16 {
    std::env::var("MOSH_DESK_PORT")
        .or_else(|_| std::env::var("PORT"))
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(3000)
}

/// The origin this desk answers on: `MOSH_DESK_PUBLIC_URL` when it sits behind a proxy, else the
/// address it listens on. `0.0.0.0` and `::` are not origins anyone types, so they become
/// localhost — the only name a person can actually use to reach a wildcard bind.
pub fn own_origin(bind: &str, port: u16) -> String {
    let declared = std::env::var("MOSH_DESK_PUBLIC_URL").ok();
    let builtin = mosh_security::builtins_enabled(|name| std::env::var(name).ok())
        .then_some(mosh_security::HOSTED_URL);
    origin_for(bind, port, declared.as_deref(), builtin)
}

/// [`own_origin`] with its two inputs passed in, so the decision can be tested without an
/// environment. `declared` is `MOSH_DESK_PUBLIC_URL`; `hosted` is the address this build is
/// deployed at, or `None` when a fork has opted out.
pub fn origin_for(bind: &str, port: u16, declared: Option<&str>, hosted: Option<&str>) -> String {
    if let Some(url) = declared {
        let url = url.trim().trim_end_matches('/');
        if !url.is_empty() {
            return url.to_string();
        }
    }
    // A desk reachable from the network that nobody has described is the hosted deployment, and
    // this build already knows that address. Saying `http://localhost:3000` there sends a browser
    // to a host that is not the desk: the sign-in cookie is filed under the wrong host and the
    // callback is refused by the brain's allowlist. A LAN desk or a fork says what it is with
    // MOSH_DESK_PUBLIC_URL; MOSH_NO_BUILTIN_ORIGINS=1 opts out of the built-in name.
    //
    // Only a wildcard bind takes this path. A specific address *is* the identity of the machine
    // it names, and rewriting it would point the browser somewhere the desk is not listening.
    let wildcard = matches!(bind.trim(), "0.0.0.0" | "::" | "[::]" | "");
    if let (true, Some(hosted)) = (wildcard, hosted) {
        return hosted.to_string();
    }
    // A loopback bind is advertised as `localhost`, not as the literal `127.0.0.1`, and that is
    // not cosmetic. A browser's cookie jar is keyed by host, so a `mosh_desk_login` cookie set
    // for `127.0.0.1` is never sent to `localhost` and vice versa -- and the README, the
    // `.env.example` and `AUTH.md` all tell people to open `localhost:3000`. Bending the loopback
    // spelling to match the documentation means the default configuration cannot produce the
    // "login browser mismatch" that comes from starting on one spelling and finishing on the
    // other. A specific bind (a LAN address, a container hostname) is still advertised as
    // itself: there, the literal address *is* the identity, and only the person running it knows
    // it.
    let host = match bind.trim() {
        "0.0.0.0" | "::" | "[::]" | "" => "localhost",
        "127.0.0.1" | "[::1]" | "::1" => "localhost",
        other => other,
    };
    format!("http://{host}:{port}")
}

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
/// `bind` and `port` are passed in rather than read here: the socket this process listens on and
/// the address its profile is derived from have to be the same string, or a desk serving the
/// network classifies itself as local and skips the refusals that protect it. They come from
/// [`configured_bind`] and [`configured_port`], which the listener also uses.
/// `own` is [`own_origin`] for that bind, passed once so the boundary, the account gate and the
/// CSP all describe the same address.
///
/// `MOSH_AUTH_DISABLED` behaves as it does in the brain — legal on loopback, refused on a
/// reachable bind.
pub fn from_env(bind: String, port: u16, own: String) -> std::io::Result<Boundary> {
    let origin_list = allowed_origins(&own);
    let declared_bind = bind.clone();
    let runtime = mosh_security::Runtime::declare(mosh_security::profile::Declaration {
        bind,
        port,
        auth_disabled: std::env::var("MOSH_AUTH_DISABLED").as_deref() == Ok("1"),
        origins: mosh_security::Origins::from_env(Some(origin_list.as_str())),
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
    // Built from the bind that was actually opened, so the names this desk answers to and the
    // address it listens on can never disagree.
    let hosts = mosh_security::Hosts::new(
        &declared_bind,
        port,
        &std::env::var("MOSH_ALLOWED_HOSTS").unwrap_or_default(),
    );
    Ok(Boundary {
        runtime,
        hosts,
        limiter: std::sync::Mutex::new(limiter),
        // The desk's page is one inline script, exactly like the brain's workspace page.
        scripts: Scripts::Inline,
        limited: PathLimits::new(LIMITED),
        allowed_headers: ALLOWED_HEADERS,
    })
}

/// The comma-separated allow-list: the desk's own origin, plus whatever the operator listed.
fn allowed_origins(own: &str) -> String {
    let mut list = own.to_string();
    if let Ok(extra) = std::env::var("MOSH_ALLOWED_ORIGINS") {
        let extra = extra.trim();
        if !extra.is_empty() {
            list.push(',');
            list.push_str(extra);
        }
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loopback_bind_is_advertised_as_localhost() {
        // The documentation tells people to open `localhost:3000`. If the desk advertised
        // `127.0.0.1` instead, the sign-in cookie would be filed under a host the page is never
        // on, and the login would fail at the last step. The two spellings have to agree.
        for bind in ["127.0.0.1", "::1", "[::1]", " 127.0.0.1 "] {
            assert_eq!(own_origin(bind, 3000), "http://localhost:3000", "bind {bind:?}");
        }
        // A wildcard bind has no name of its own, and this build knows where it is deployed: an
        // undeclared wildcard desk is the hosted one. A fork opts out, and then a wildcard bind is
        // advertised as localhost again.
        let hosted = Some(mosh_security::HOSTED_URL);
        for wildcard in ["0.0.0.0", "::", "[::]", ""] {
            assert_eq!(origin_for(wildcard, 3000, None, hosted), mosh_security::HOSTED_URL);
        }
        for wildcard in ["0.0.0.0", "::", ""] {
            assert_eq!(origin_for(wildcard, 3000, None, None), "http://localhost:3000");
        }
        // A LAN address or a bare port is a name the operator typed, and it stays theirs.
        assert_eq!(origin_for("192.168.1.20", 3000, None, hosted), "http://192.168.1.20:3000");
    }

    #[test]
    fn a_specific_bind_is_advertised_as_itself() {
        // A LAN address or a container hostname *is* the identity; rewriting it to localhost
        // would point the browser somewhere the desk is not listening.
        assert_eq!(own_origin("192.168.1.20", 3000), "http://192.168.1.20:3000");
        assert_eq!(own_origin("desk.internal", 8080), "http://desk.internal:8080");
    }

    #[test]
    fn the_public_url_override_wins_and_is_trimmed() {
        // The operator's declaration is the whole identity when it is set: a wildcard desk behind
        // a proxy names itself, and that name wins over both localhost and the built-in.
        let hosted = Some(mosh_security::HOSTED_URL);
        let declared = Some("  https://desk.example/  ");
        assert_eq!(origin_for("0.0.0.0", 3000, declared, hosted), "https://desk.example");
        assert_eq!(origin_for("0.0.0.0", 3000, Some("   "), hosted), mosh_security::HOSTED_URL);
        assert_eq!(origin_for("127.0.0.1", 3000, Some(""), None), "http://localhost:3000");
    }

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

    #[test]
    fn the_desk_can_always_reach_itself() {
        // A wildcard bind with no known deployment is reachable as localhost, and that is the
        // name a person types.
        assert_eq!(origin_for("0.0.0.0", 3000, None, None), "http://localhost:3000");
        assert_eq!(origin_for("::", 3000, None, None), "http://localhost:3000");
        // Loopback is advertised as `localhost` on every spelling, because that is the name the
        // documentation tells people to type -- and a browser files the sign-in cookie per host,
        // so advertising the literal `127.0.0.1` while the docs say `localhost` is a login that
        // fails at the last step.
        assert_eq!(own_origin("127.0.0.1", 3001), "http://localhost:3001");
        assert_eq!(own_origin("192.168.1.20", 3000), "http://192.168.1.20:3000");
        // The desk's own origin must pass the very check that will judge its writes.
        let origins = mosh_security::Origins::parse(&own_origin("127.0.0.1", 3000));
        assert!(origins.expect("a valid origin").permits(Some("http://localhost:3000")));
    }

    #[test]
    fn a_foreign_origin_is_not_helloed_just_because_the_desk_has_one() {
        let desk = mosh_security::Origins::parse("http://localhost:3000").expect("valid");
        assert!(desk.permits(Some("http://localhost:3000")));
        assert!(!desk.permits(Some("https://evil.example")));
        assert!(!desk.permits(Some("http://localhost:3001")), "a port is part of the origin");
        // No `Origin` header at all is a same-origin or non-browser caller; the auth gate is what
        // authenticates those writes, and CORS has nothing to say about them.
        assert!(desk.permits(None));
    }
}
