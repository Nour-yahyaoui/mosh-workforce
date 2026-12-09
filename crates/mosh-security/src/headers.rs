//! The response header set that turns a browser into a collaborator instead of a threat.
//!
//! These are plain `(name, value)` pairs, not an Actix middleware, so the desk, the brain
//! and any future server share one definition and one test.

use std::borrow::Cow;

use crate::origins::Origins;

/// One response header.
pub type Header = (Cow<'static, str>, Cow<'static, str>);

/// The process's opinion about its own front door, which changes two headers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Secure {
    /// Plain HTTP on loopback: HSTS would pin a scheme the next localhost app cannot use.
    Off,
    /// HTTPS in front: the browser may remember that this host is HTTPS-only.
    On,
}

/// How the served pages are built. This is what decides whether inline script is allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scripts {
    /// The desk's page: one inline `<script>` contains the whole application.
    Inline,
    /// Everything is in a file served from this origin, so inline script can be refused and
    /// the policy still holds.
    ExternalOnly,
}

/// Where the page may send form submissions, connect, and be framed from.
///
/// `resource` — images, fonts, stylesheets — is always `'self'`; the desk vendors what it
/// needs instead of calling a CDN, so a third-party origin here would be a mistake, not a
/// requirement.
pub struct Policy<'a> {
    /// Extra origins allowed for `connect-src` (a desk talking to a brain on another port).
    pub connect: &'a Origins,
    pub scripts: Scripts,
    pub secure: Secure,
}

/// Build the header list.
///
/// The five that carry their weight:
///
/// - `Content-Security-Policy` — no script from another origin, no plugin content, no
///   `<base>` rewriting, and framing limited to this origin. With [`Scripts::ExternalOnly`]
///   inline script is refused as well; with [`Scripts::Inline`] it is allowed for this page
///   only, because the alternative is a nonce plumbed through an embedded template.
/// - `X-Frame-Options` — `SAMEORIGIN` for the browsers and proxies that never learned the
///   `frame-ancestors` directive. Both are sent because they fail closed independently.
/// - `X-Content-Type-Options: nosniff` — a JSON error page must never be interpreted as HTML.
/// - `Referrer-Policy: same-origin` — an account-bearing page leaks no URL to anyone.
/// - `Permissions-Policy` — the desk uses none of these; refusing them costs nothing and
///   survives a compromised script.
///
/// `Strict-Transport-Security` is only sent over HTTPS: sending it from `http://localhost`
/// makes the browser refuse plaintext for that host afterwards, which breaks the next local
/// app the developer starts.
pub fn headers(policy: &Policy<'_>) -> Vec<Header> {
    let scripts = match policy.scripts {
        Scripts::Inline => "script-src 'self' 'unsafe-inline'",
        Scripts::ExternalOnly => "script-src 'self'",
    };
    let mut connect = String::from("connect-src 'self'");
    for origin in policy.connect.origins() {
        connect.push(' ');
        connect.push_str(&origin.to_string());
    }
    let csp = format!(
        "default-src 'self'; {scripts}; style-src 'self' 'unsafe-inline'; \
         img-src 'self' data: blob:; font-src 'self' data:; {connect}; \
         frame-src 'self' blob:; frame-ancestors 'self'; form-action 'self'; \
         base-uri 'none'; object-src 'none'"
    );

    let mut headers: Vec<Header> = vec![
        (Cow::Borrowed("Content-Security-Policy"), Cow::Owned(csp)),
        (Cow::Borrowed("X-Frame-Options"), Cow::Borrowed("SAMEORIGIN")),
        (Cow::Borrowed("X-Content-Type-Options"), Cow::Borrowed("nosniff")),
        (Cow::Borrowed("Referrer-Policy"), Cow::Borrowed("same-origin")),
        (
            Cow::Borrowed("Permissions-Policy"),
            Cow::Borrowed("camera=(), microphone=(), geolocation=(), payment=(), usb=()"),
        ),
    ];
    if policy.secure == Secure::On {
        headers.push((
            Cow::Borrowed("Strict-Transport-Security"),
            Cow::Borrowed("max-age=31536000; includeSubDomains"),
        ));
    }
    headers
}
