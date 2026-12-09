//! The request boundary: CORS on an exact allow-list, security headers on every response, and
//! a per-client limit in front of the one route that spends money.
//!
//! The decisions themselves live in `mosh-security`, which knows nothing about Actix. This
//! module is the thin layer that gives them a request and writes them onto a response.
//!
//! **Why the limiter is a middleware.** It has to run after the session lookup, so the cheapest
//! possible request — one that never resolves to an account — still costs a slot and still
//! stops: an anonymous flood must be refused before it reaches a provider. Being a middleware
//! also means the limit holds even if a router forgets to call it.

use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::http::header::{
    HeaderName, HeaderValue, ACCESS_CONTROL_ALLOW_CREDENTIALS, ACCESS_CONTROL_ALLOW_HEADERS,
    ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN, ACCESS_CONTROL_MAX_AGE,
    ACCESS_CONTROL_REQUEST_HEADERS, CACHE_CONTROL,
};
use actix_web::middleware::Next;
use actix_web::{web, HttpResponse};
use mosh_security::headers::{headers, Policy, Scripts, Secure};
use mosh_security::profile::client_ip;
use mosh_security::rate_limit::REFUSAL_CODE;
use mosh_security::{Profile, RateLimit, Runtime};
use serde_json::json;

/// Everything the boundary needs, built once at startup.
pub struct Boundary {
    pub runtime: Runtime,
    /// The limiter for `POST /api/chat`. A `None` limit inside it means the limiter is off.
    pub limiter: std::sync::Mutex<RateLimit>,
    /// Inline script is allowed only for a page this server renders itself.
    pub scripts: Scripts,
}

/// The one route this limits: the one that calls a model and spends a daily grant.
const LIMITED_PATH: &str = "/api/chat";

/// The methods the routers serve, plus the preflight method.
const ALLOWED_METHODS: &str = "GET, POST, DELETE, OPTIONS";

/// Request headers a browser may send cross-origin. `authorization` carries the bearer token;
/// the `x-mosh-` headers identify the account and visitor a grant belongs to. Anything else is
/// not part of the API.
const ALLOWED_HEADERS: &str =
    "authorization, content-type, x-mosh-account, x-mosh-visitor, x-mosh-neon-intent";

/// How long a browser may cache the preflight answer. Deliberately short: a corrected
/// allow-list takes effect within the minute after the process restarts.
const PREFLIGHT_MAX_AGE: &str = "60";

/// Apply the boundary to one request: limit, CORS, the handler, then headers.
pub async fn apply(
    req: ServiceRequest,
    next: Next<impl actix_web::body::MessageBody + 'static>,
) -> Result<ServiceResponse<actix_web::body::BoxBody>, actix_web::Error> {
    let Some(boundary) = req.app_data::<web::Data<Boundary>>().cloned() else {
        // Never silently unguarded. A missing boundary is a wiring bug, and the honest answer
        // is a refusal rather than a response with no CORS decision and no limit.
        return Ok(req.into_response(HttpResponse::InternalServerError().json(
            json!({ "error": "security boundary not configured" }),
        )));
    };

    if req.path() == LIMITED_PATH && req.method() == actix_web::http::Method::POST {
        if let Some(refusal) = limit_hit(&boundary, &req)? {
            return Ok(req.into_response(refusal));
        }
    }

    let origin = req.headers().get("origin").and_then(|value| value.to_str().ok());
    let permitted = origin.and_then(|origin| boundary.runtime.origins.allow_origin(Some(origin)));

    // A preflight is answered here and goes no further: the gate requires a session for writes,
    // and a browser's own probe carries no credentials yet.
    if req.method() == actix_web::http::Method::OPTIONS {
        let requested = req
            .headers()
            .get(ACCESS_CONTROL_REQUEST_HEADERS)
            .and_then(|value| value.to_str().ok());
        let mut response = HttpResponse::NoContent();
        if let Some(origin) = &permitted {
            response.insert_header((ACCESS_CONTROL_ALLOW_ORIGIN, origin.as_str()));
            response.insert_header((ACCESS_CONTROL_ALLOW_METHODS, ALLOWED_METHODS));
            response.insert_header((ACCESS_CONTROL_ALLOW_HEADERS, preflight_headers(requested)));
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
/// `Ok(None)` is a granted request; `Ok(Some(response))` is the refusal to return as-is. The
/// `Result` exists so the caller can use `?` rather than an `if let` clippy rewrites — and so a
/// future locking step that can fail has somewhere to report it.
fn limit_hit(
    boundary: &Boundary,
    req: &ServiceRequest,
) -> Result<Option<HttpResponse>, actix_web::Error> {
    let mut limiter = crate::lock::lock(&boundary.limiter, "chat rate limit");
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

/// The header list to answer a preflight with.
///
/// A browser may ask for exactly what it will send, and the answer is our list rather than its
/// request: echoing whatever was asked for would let a page send a header this API never reads.
fn preflight_headers(requested: Option<&str>) -> &'static str {
    match requested {
        Some(requested) if !requested_headers_allowed(requested) => "",
        _ => ALLOWED_HEADERS,
    }
}

/// Does the browser's requested header list stay inside what is allowed?
fn requested_headers_allowed(requested: &str) -> bool {
    requested.split(',').all(|name| {
        let name = name.trim().to_ascii_lowercase();
        !name.is_empty() && ALLOWED_HEADERS.split(',').any(|allowed| allowed.trim() == name)
    })
}

/// Copy the policy onto a real response: CORS permission first, then the header set that every
/// response carries.
fn decorate(
    headers_mut: &mut actix_web::http::header::HeaderMap,
    boundary: &Boundary,
    permitted: Option<&str>,
) {
    let secure = match boundary.runtime.profile {
        Profile::Hosted => Secure::On,
        Profile::Local => Secure::Off,
    };
    let policy = Policy { connect: &boundary.runtime.origins, scripts: boundary.scripts, secure };
    for (name, value) in headers(&policy) {
        if let (Ok(name), Ok(value)) =
            (HeaderName::from_bytes(name.as_bytes()), HeaderValue::from_str(value.as_ref()))
        {
            headers_mut.insert(name, value);
        }
    }

    // `Vary: Origin` is what stops a cache from handing one allowed origin's response to
    // another. It is set whether or not this particular request was permitted.
    headers_mut.append(HeaderName::from_static("vary"), HeaderValue::from_static("Origin"));
    if let Some(origin) = permitted.and_then(|origin| HeaderValue::from_str(origin).ok()) {
        headers_mut.insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        headers_mut.insert(ACCESS_CONTROL_ALLOW_CREDENTIALS, HeaderValue::from_static("true"));
        headers_mut.insert(ACCESS_CONTROL_ALLOW_METHODS, HeaderValue::from_static(ALLOWED_METHODS));
        headers_mut.insert(ACCESS_CONTROL_ALLOW_HEADERS, HeaderValue::from_static(ALLOWED_HEADERS));
    }
    headers_mut.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_declared_headers_survive_a_preflight() {
        assert_eq!(preflight_headers(Some("authorization, content-type")), ALLOWED_HEADERS);
        assert_eq!(preflight_headers(None), ALLOWED_HEADERS);
        // One undeclared header invalidates the whole answer rather than silently dropping it:
        // a browser that thinks it may send `x-evil` must be told no.
        assert_eq!(preflight_headers(Some("authorization, x-evil")), "");
        assert!(!requested_headers_allowed("content-type, x-forwarded-for"));
        assert!(requested_headers_allowed("Authorization, X-Mosh-Account"));
    }

    #[test]
    fn the_limited_route_and_method_are_the_ones_that_spend() {
        assert_eq!(LIMITED_PATH, "/api/chat");
        assert!(ALLOWED_METHODS.contains("POST"));
        assert!(!ALLOWED_METHODS.contains("PUT"));
        assert!(!ALLOWED_HEADERS.contains('*'));
    }
}
