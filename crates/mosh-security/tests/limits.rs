//! How often one caller may ask, and what every answer is allowed to say about itself.
//!
//! The two halves belong together because they are the two ways a working endpoint becomes an
//! abused one: asked too often, and framed or sniffed by a page that should not have it.

use std::borrow::Cow;
use std::time::{Duration, Instant};

use mosh_security::headers::{headers, Policy, Scripts, Secure};
use mosh_security::origins::Origins;
use mosh_security::rate_limit::{Limit, RateLimit, REFUSAL_CODE};

fn origins(list: &str) -> Origins {
    Origins::parse(list).expect("a valid allow-list")
}

// ---------------------------------------------------------------- rate limit

fn minute() -> Limit {
    Limit::new(12, Duration::from_secs(60))
}

#[test]
fn the_default_is_twelve_heavy_requests_a_minute() {
    let default = Limit::parse(None).expect("the default is valid").expect("and is not off");
    assert_eq!(default, minute());
    assert_eq!(Limit::parse(Some(" ")), Ok(Some(minute())));
}

#[test]
fn a_limit_is_written_as_requests_over_seconds() {
    assert_eq!(Limit::parse(Some("5/30")), Ok(Some(Limit::new(5, Duration::from_secs(30)))));
    assert!(Limit::parse(Some("12")).is_err(), "a bare number has no window");
    assert!(Limit::parse(Some("12/")).is_err());
    assert!(Limit::parse(Some("many/60")).is_err());
}

#[test]
fn the_limiter_is_only_off_when_someone_says_so() {
    assert_eq!(Limit::parse(Some("off")), Ok(None));
    assert_eq!(Limit::parse(Some("OFF")), Ok(None));
    assert_eq!(Limit::parse(Some("0/60")), Ok(None));
    let mut off = RateLimit::new(None);
    let now = Instant::now();
    for _ in 0..1_000 {
        assert!(off.check("one-caller", now).is_ok());
    }
}

#[test]
fn one_request_over_the_limit_is_refused_with_a_retry_time() {
    let mut limiter = RateLimit::new(Some(minute()));
    let now = Instant::now();
    for _ in 0..12 {
        assert!(limiter.check("caller", now).is_ok());
    }
    let refused = limiter.check("caller", now).expect_err("the thirteenth is refused");
    assert_eq!(refused.limit, 12);
    assert!((1..=60).contains(&refused.retry_after), "{refused:?}");
}

#[test]
fn a_refusal_does_not_extend_the_window() {
    let mut limiter = RateLimit::new(Some(Limit::new(1, Duration::from_secs(10))));
    let start = Instant::now();
    assert!(limiter.check("caller", start).is_ok());
    assert!(limiter.check("caller", start + Duration::from_secs(5)).is_err());
    // Hammering while refused must not push the free slot further away.
    assert!(limiter.check("caller", start + Duration::from_secs(9)).is_err());
    assert!(limiter.check("caller", start + Duration::from_secs(10)).is_ok());
}

#[test]
fn the_window_slides_instead_of_resetting_on_a_clock() {
    let mut limiter = RateLimit::new(Some(Limit::new(2, Duration::from_secs(10))));
    let start = Instant::now();
    assert!(limiter.check("caller", start).is_ok());
    assert!(limiter.check("caller", start + Duration::from_secs(5)).is_ok());
    assert!(limiter.check("caller", start + Duration::from_secs(6)).is_err());
    // The first request has aged out, so a slot is free even though the second has not.
    assert!(limiter.check("caller", start + Duration::from_secs(10)).is_ok());
}

#[test]
fn callers_do_not_spend_each_others_requests() {
    let mut limiter = RateLimit::new(Some(Limit::new(1, Duration::from_secs(60))));
    let now = Instant::now();
    assert!(limiter.check("first", now).is_ok());
    assert!(limiter.check("second", now).is_ok());
    assert!(limiter.check("first", now).is_err());
}

#[test]
fn the_table_stays_bounded_against_a_scanner() {
    let mut limiter = RateLimit::new(Some(Limit::new(1, Duration::from_secs(60))));
    let now = Instant::now();
    for index in 0..(RateLimit::MAX_KEYS + 500) {
        assert!(limiter.check(&format!("caller-{index}"), now).is_ok());
    }
    assert!(
        limiter.tracked() <= RateLimit::MAX_KEYS,
        "{} keys tracked, cap is {}",
        limiter.tracked(),
        RateLimit::MAX_KEYS
    );
}

#[test]
fn sweeping_forgets_callers_that_stopped_asking() {
    let mut limiter = RateLimit::new(Some(Limit::new(2, Duration::from_secs(10))));
    let start = Instant::now();
    limiter.check("gone", start).expect("granted");
    limiter.check("also-gone", start).expect("granted");
    assert_eq!(limiter.tracked(), 2);
    limiter.sweep(start + Duration::from_secs(11));
    assert_eq!(limiter.tracked(), 0);
}

#[test]
fn the_refusal_code_is_not_the_quota_code() {
    assert_eq!(REFUSAL_CODE, "rate_limited");
    assert_ne!(REFUSAL_CODE, "daily_grant_exhausted");
}

// ---------------------------------------------------------------- headers

#[test]
fn inline_script_is_allowed_only_for_the_page_that_needs_it() {
    let inline = headers(&Policy {
        connect: &origins(""),
        scripts: Scripts::Inline,
        secure: Secure::On,
    });
    let policy = header_value(&inline, "Content-Security-Policy").expect("a CSP is always sent");
    let scripts = directive(policy, "script-src").expect("a script-src directive");
    assert!(scripts.contains("'unsafe-inline'"), "this page needs its inline script: {scripts}");

    let external = headers(&Policy {
        connect: &origins(""),
        scripts: Scripts::ExternalOnly,
        secure: Secure::On,
    });
    let policy = header_value(&external, "Content-Security-Policy").expect("a CSP is always sent");
    let scripts = directive(policy, "script-src").expect("a script-src directive");
    assert_eq!(scripts.trim(), "'self'", "only this origin's scripts: {scripts}");
    assert!(!scripts.contains("unsafe-inline"), "scripts may not be inline: {scripts}");
    // A style attribute is not a script injection; the inline style allowance stays.
    let styles = directive(policy, "style-src").expect("a style-src directive");
    assert!(styles.contains("'unsafe-inline'"), "the style allowance is still there: {styles}");
    let other = directive(policy, "default-src").expect("a default-src directive");
    assert_eq!(other.trim(), "'self'", "{other}");
}

#[test]
fn framing_sniffing_and_base_rewriting_are_refused() {
    let list = headers(&Policy {
        connect: &origins(""),
        scripts: Scripts::ExternalOnly,
        secure: Secure::Off,
    });
    assert_eq!(header_value(&list, "X-Frame-Options"), Some("SAMEORIGIN"));
    assert_eq!(header_value(&list, "X-Content-Type-Options"), Some("nosniff"));
    assert_eq!(header_value(&list, "Referrer-Policy"), Some("same-origin"));
    let policy = header_value(&list, "Content-Security-Policy").expect("CSP");
    let required =
        ["frame-ancestors 'self'", "base-uri 'none'", "object-src 'none'", "form-action 'self'"];
    for directive in required {
        assert!(policy.contains(directive), "{directive} missing from {policy}");
    }
    let permissions = header_value(&list, "Permissions-Policy").expect("permissions");
    assert!(permissions.contains("microphone=()"));
}

#[test]
fn transport_security_is_promised_only_over_https() {
    let plain_list = headers(&Policy {
        connect: &origins(""),
        scripts: Scripts::Inline,
        secure: Secure::Off,
    });
    let plain = header_value(&plain_list, "Strict-Transport-Security");
    assert_eq!(plain, None, "HSTS on http://localhost would break the next local app");

    let tls_list = headers(&Policy {
        connect: &origins(""),
        scripts: Scripts::Inline,
        secure: Secure::On,
    });
    let tls = header_value(&tls_list, "Strict-Transport-Security");
    assert!(tls.expect("sent over https").contains("max-age=31536000"));
}

#[test]
fn connect_src_lists_the_allow_list_and_nothing_wildcards() {
    let list = headers(&Policy {
        connect: &origins("https://brain.example, http://localhost:8080"),
        scripts: Scripts::Inline,
        secure: Secure::On,
    });
    let policy = header_value(&list, "Content-Security-Policy").expect("CSP");
    let expected = "connect-src 'self' https://brain.example http://localhost:8080";
    assert!(policy.contains(expected), "{policy}");
    for (name, value) in &list {
        assert_ne!(value.as_ref(), "*", "{name} must never be a wildcard");
        // `'self'` is a keyword with quotes; a bare `*` inside a directive is the risk.
        assert!(!value.contains("*"), "{name} contains a wildcard: {value}");
    }
}


type Headers = [(Cow<'static, str>, Cow<'static, str>)];

/// The named directive of a CSP, without its own name: `script-src 'self'` -> `'self'`.
///
/// Assertions about a policy have to look inside one directive. A whole-policy `contains` is
/// how `style-src 'unsafe-inline'` made a test about scripts fail — the string was there, just
/// not where the test meant.
fn directive<'a>(policy: &'a str, name: &str) -> Option<&'a str> {
    policy.split(';').map(str::trim).find_map(|part| part.strip_prefix(name))
}

fn header_value<'a>(list: &'a Headers, name: &str) -> Option<&'a str> {
    list.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_ref())
}
