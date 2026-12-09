//! `mosh-security-actix` — the request boundary from [`mosh_security`] as an Actix middleware.
//!
//! One implementation, two servers. Before this crate existed the brain had a boundary and the
//! desk did not, and the difference was invisible until someone read both `main`s: the desk kept
//! `Cors::permissive()` long after the brain stopped. Anything that can be got wrong in two
//! places eventually is, so the policy and its wiring live in one place and each server supplies
//! only what is genuinely its own — its paths and its port.
//!
//! What a server chooses is [`Boundary`]: the runtime profile (derived from the bind address),
//! the origin allow-list, which paths may spend money, and which headers a browser may send.
//! Everything else — the preflight answer, the header set, the refusal shape — is fixed here.

use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::header::{
    HeaderMap, HeaderName, HeaderValue, ACCESS_CONTROL_ALLOW_CREDENTIALS,
    ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
    ACCESS_CONTROL_MAX_AGE, ACCESS_CONTROL_REQUEST_HEADERS, CACHE_CONTROL,
};
use actix_web::middleware::Next;
use actix_web::{web, HttpResponse};
use mosh_security::headers::{headers, Policy, Scripts, Secure};

/// Re-exported so a caller constructing a [`Boundary`] does not have to reach into
/// `mosh-security` for the page-scripting policy.
pub use mosh_security::headers::Scripts as PageScripts;
use mosh_security::profile::client_ip;
use mosh_security::rate_limit::REFUSAL_CODE;
use mosh_security::{Profile, RateLimit, Runtime};
use serde_json::json;

/// Everything the boundary needs, built once at startup and shared through `web::Data`.
pub struct Boundary {
    /// Where this process is allowed to exist; refuses an unsafe start before serving anything.
    pub runtime: Runtime,
    /// The per-client limiter. A `None` limit inside it means the limiter is off.
    pub limiter: std::sync::Mutex<RateLimit>,
    /// Whether the pages this server renders need inline script.
    pub scripts: Scripts,
    /// Paths that may spend money and are therefore rate limited. Matched with
    /// [`PathLimits::matches`], which understands `{param}` segments, because the desk's spending
    /// routes carry a chat or run id and `req.path()` holds the id, not a placeholder.
    pub limited: PathLimits,
    /// Cross-origin request headers a browser may send. `authorization` belongs here for any
    /// server that authenticates with a bearer token in a header.
    pub allowed_headers: &'static str,
    /// The names a request's `Host` header may carry. Checked before any handler runs, because
    /// every cross-origin decision downstream compares the browser's `Origin` against this same
    /// header — and an attacker who points their own DNS name at this server controls both.
    pub hosts: mosh_security::Hosts,
}

/// A list of path patterns; `{name}` matches exactly one path segment.
///
/// The brain's routes are fixed strings (`/api/chat`), the desk's carry ids
/// (`/api/desk/chats/{id}/send`). An exact-string comparison would silently match nothing and
/// leave the spending routes unthrottled — a limit that never fires reads exactly like a limit
/// that is working, which is why this is a type and not a convention.
#[derive(Clone, Copy, Debug)]
pub struct PathLimits(&'static [&'static str]);

impl PathLimits {
    /// Treat these patterns as limited.
    pub const fn new(patterns: &'static [&'static str]) -> Self {
        Self(patterns)
    }

    /// The patterns themselves, for logging and tests.
    pub const fn patterns(&self) -> &'static [&'static str] {
        self.0
    }

    /// Whether `path` matches any pattern. Whole segments only: `/api/chat` does not match
    /// `/api/chatter`, and a pattern ending in `{id}` does not match a deeper path.
    pub fn matches(&self, path: &str) -> bool {
        self.0.iter().any(|pattern| pattern_matches(pattern, path))
    }
}

/// `pattern` against `path`, segment by segment. `{name}` is one segment, anything else is
/// literal. A trailing slash is ignored on both, so `/api/chat/` matches `/api/chat`.
fn pattern_matches(pattern: &str, path: &str) -> bool {
    let trim = |value: &str| value.trim_end_matches('/').to_string();
    let (pattern, path) = (trim(pattern), trim(path));
    let mut want = pattern.split('/');
    let mut got = path.split('/');
    loop {
        match (want.next(), got.next()) {
            (None, None) => return true,
            (Some(""), Some("")) => continue,
            (Some(part), Some(segment)) if is_placeholder(part) => {
                if segment.is_empty() {
                    return false;
                }
            }
            (Some(part), Some(segment)) if part == segment => {}
            _ => return false,
        }
    }
}

fn is_placeholder(segment: &str) -> bool {
    segment.starts_with('{') && segment.ends_with('}') && segment.len() > 2
}

/// The methods both servers serve, plus the preflight method.
const ALLOWED_METHODS: &str = "GET, POST, DELETE, OPTIONS";

/// How long a browser may cache the preflight answer. Deliberately short: a corrected
/// allow-list takes effect within the minute after the process restarts.
const PREFLIGHT_MAX_AGE: &str = "60";

/// Apply the boundary to one request: limit, CORS decision, the handler, then headers.
pub async fn apply(
    req: ServiceRequest,
    next: Next<impl actix_web::body::MessageBody + 'static>,
) -> Result<ServiceResponse<actix_web::body::BoxBody>, actix_web::Error> {
    let Some(boundary) = req.app_data::<web::Data<Boundary>>().cloned() else {
        // Never silently unguarded. A missing boundary is a wiring bug, and the honest answer is
        // a refusal rather than a response with no CORS decision and no limit.
        return Ok(req.into_response(
            HttpResponse::InternalServerError()
                .json(json!({ "error": "security boundary not configured" })),
        ));
    };

    // Is this request even addressed to us? A `Host` we do not answer to is the signature of
    // DNS rebinding: the attacker's name resolves here, so the browser sends it in both `Host`
    // and `Origin`, and the comparison every downstream check makes would agree with itself.
    if !boundary.hosts.permits(req.headers().get("host").and_then(|v| v.to_str().ok())) {
        let host = req.headers().get("host").and_then(|v| v.to_str().ok()).unwrap_or("");
        log::warn!("request refused: Host {host:?} is not one of this server's names");
        return Ok(req.into_response(
            HttpResponse::MisdirectedRequest()
                .insert_header(("Cache-Control", "no-store"))
                .json(json!({ "error": "request Host is not served here" })),
        ));
    }

    if req.method() == actix_web::http::Method::POST && boundary.limited.matches(req.path()) {
        if let Some(refusal) = limit_hit(&boundary, &req)? {
            return Ok(req.into_response(refusal));
        }
    }

    let origin = req.headers().get("origin").and_then(|value| value.to_str().ok());
    let permitted = origin.and_then(|origin| boundary.runtime.origins.allow_origin(Some(origin)));

    // A preflight is answered here and goes no further: the auth gate requires a session for
    // writes, and a browser's own probe carries no credentials yet.
    if req.method() == actix_web::http::Method::OPTIONS {
        let requested =
            req.headers().get(ACCESS_CONTROL_REQUEST_HEADERS).and_then(|value| value.to_str().ok());
        let mut response = HttpResponse::NoContent();
        if let Some(origin) = &permitted {
            response.insert_header((ACCESS_CONTROL_ALLOW_ORIGIN, origin.as_str()));
            response.insert_header((ACCESS_CONTROL_ALLOW_METHODS, ALLOWED_METHODS));
            response.insert_header((
                ACCESS_CONTROL_ALLOW_HEADERS,
                preflight_headers(boundary.allowed_headers, requested),
            ));
            response.insert_header((ACCESS_CONTROL_MAX_AGE, PREFLIGHT_MAX_AGE));
        }
        let mut response = response.finish();
        decorate(response.headers_mut(), &boundary, permitted.as_deref());
        return Ok(req.into_response(response));
    }

    let mut response = next.call(req).await?.map_into_boxed_body();
    decorate(response.headers_mut(), &boundary, permitted.as_deref());
    Ok(response)
}

/// Record one request against the caller, or refuse it.
///
/// `Ok(None)` is a granted request; `Ok(Some(response))` is a refusal to return as-is.
fn limit_hit(
    boundary: &Boundary,
    req: &ServiceRequest,
) -> Result<Option<HttpResponse>, actix_web::Error> {
    let mut limiter = lock(&boundary.limiter);
    if limiter.limit().is_none() {
        return Ok(None);
    }
    let peer = req.peer_addr().map(|address| address.ip().to_string());
    let forwarded = req.headers().get("x-forwarded-for").and_then(|value| value.to_str().ok());
    let caller = client_ip(peer.as_deref(), forwarded, boundary.runtime.trusted_proxy);
    match limiter.check(&caller, std::time::Instant::now()) {
        Ok(()) => Ok(None),
        Err(refused) => Ok(Some(
            HttpResponse::TooManyRequests()
                .insert_header(("Retry-After", refused.retry_after.to_string()))
                .insert_header(("X-RateLimit-Limit", refused.limit.to_string()))
                .json(json!({
                    "error": "Too many heavy requests from this client; wait a moment and retry",
                    "code": REFUSAL_CODE,
                    "retry_after": refused.retry_after,
                })),
        )),
    }
}

/// Poison-tolerant locking. A panic while this lock is held poisons it for every later caller;
/// the state behind it is a counter table, not a transaction, so serving on is better than
/// turning one panic into a permanently unthrottled endpoint.
fn lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| {
        log::error!("rate-limit mutex was poisoned by an earlier panic; recovering");
        poisoned.into_inner()
    })
}

/// The header list to answer a preflight with.
///
/// The answer is our list, not the browser's request: echoing whatever was asked for would let a
/// page send a header this API never reads.
fn preflight_headers<'a>(allowed: &'a str, requested: Option<&str>) -> &'a str {
    match requested {
        Some(requested) if !requested_headers_allowed(allowed, requested) => "",
        _ => allowed,
    }
}

/// Does the browser's requested header list stay inside what is allowed?
fn requested_headers_allowed(allowed: &str, requested: &str) -> bool {
    requested.split(',').all(|name| {
        let name = name.trim().to_ascii_lowercase();
        !name.is_empty() && allowed.split(',').any(|permitted| permitted.trim() == name)
    })
}

/// Copy the policy onto a real response: CORS permission first, then the header set every
/// response carries.
fn decorate(headers_mut: &mut HeaderMap, boundary: &Boundary, permitted: Option<&str>) {
    let secure = match boundary.runtime.profile {
        Profile::Hosted => Secure::On,
        Profile::Local => Secure::Off,
    };
    let policy = Policy {
        connect: &boundary.runtime.origins,
        scripts: boundary.scripts,
        secure,
    };
    for (name, value) in headers(&policy) {
        if let (Ok(name), Ok(value)) =
            (HeaderName::from_bytes(name.as_bytes()), HeaderValue::from_str(value.as_ref()))
        {
            headers_mut.insert(name, value);
        }
    }

    // `Vary: Origin` stops a cache handing one allowed origin's response to another. It is set
    // whether or not this particular request was permitted.
    headers_mut.append(HeaderName::from_static("vary"), HeaderValue::from_static("Origin"));
    if let Some(origin) = permitted.and_then(|origin| HeaderValue::from_str(origin).ok()) {
        headers_mut.insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        headers_mut.insert(ACCESS_CONTROL_ALLOW_CREDENTIALS, HeaderValue::from_static("true"));
        headers_mut.insert(ACCESS_CONTROL_ALLOW_METHODS, HeaderValue::from_static(ALLOWED_METHODS));
        headers_mut.insert(
            ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_str(boundary.allowed_headers)
                .unwrap_or_else(|_| HeaderValue::from_static("authorization, content-type")),
        );
    }
    headers_mut.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
}

#[cfg(test)]
mod tests {
    use super::*;

    const BRAIN_HEADERS: &str =
        "authorization, content-type, x-mosh-account, x-mosh-visitor, x-mosh-neon-intent";

    #[test]
    fn only_declared_headers_survive_a_preflight() {
        let allowed = preflight_headers(BRAIN_HEADERS, Some("authorization, content-type"));
        assert_eq!(allowed, BRAIN_HEADERS);
        assert_eq!(preflight_headers(BRAIN_HEADERS, None), BRAIN_HEADERS);
        // One undeclared header invalidates the whole answer rather than silently dropping it: a
        // browser that thinks it may send `x-evil` must be told no.
        assert_eq!(preflight_headers(BRAIN_HEADERS, Some("authorization, x-evil")), "");
        assert!(!requested_headers_allowed(BRAIN_HEADERS, "content-type, x-forwarded-for"));
        assert!(requested_headers_allowed(BRAIN_HEADERS, "Authorization, X-Mosh-Account"));
    }

    #[test]
    fn a_limited_path_with_an_id_is_still_limited() {
        let desk = PathLimits::new(&[
            "/api/desk/chats/{id}/send",
            "/api/desk/chats/{id}/stream",
            "/api/desk/runs/{id}/execute",
        ]);
        // The routes as a browser calls them: the id is in the path, not a placeholder.
        for path in [
            "/api/desk/chats/7f3a/send",
            "/api/desk/chats/7f3a/stream",
            "/api/desk/runs/1/execute",
            "/api/desk/chats/7f3a/send/",
        ] {
            assert!(desk.matches(path), "{path} spends money and must be limited");
        }
        // Everything that only looks like a spending route stays untouched.
        for path in [
            "/api/desk/chats/7f3a",
            "/api/desk/chats/7f3a/send/now",
            "/api/desk/chats//send",
            "/api/desk/chats",
            "/api/desk/runs/1/execute/",
            "/health",
        ] {
            let expected = path == "/api/desk/runs/1/execute/";
            assert_eq!(desk.matches(path), expected, "unexpected verdict for {path}");
        }
    }

    #[test]
    fn a_fixed_path_matches_only_itself_and_an_empty_list_matches_nothing() {
        let brain = PathLimits::new(&["/api/chat"]);
        assert!(brain.matches("/api/chat"));
        assert!(brain.matches("/api/chat/"));
        assert!(!brain.matches("/api/chatter"), "a prefix is not a match");
        assert!(!brain.matches("/api/chat/42"), "a deeper path is not a match");
        assert!(!brain.matches("/"));
        // The failure this type exists to prevent: a limit that matches nothing.
        assert!(!PathLimits::new(&[]).matches("/api/chat"));
        assert_eq!(brain.patterns(), &["/api/chat"]);
    }

    #[test]
    fn a_wildcard_is_never_offered_and_no_extra_method_is() {
        assert!(!BRAIN_HEADERS.contains('*'));
        assert!(ALLOWED_METHODS.contains("POST"));
        assert!(!ALLOWED_METHODS.contains("PUT"));
        assert!(!ALLOWED_METHODS.contains("PATCH"));
    }
}
