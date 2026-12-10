//! Where a request may come from, and what a process may do at all.
//!
//! Each test names a failure seen in a real deployment: an origin that looks right and is not,
//! and a server that starts with authentication off on a public port.

use mosh_security::deployment::{origins_with_builtins, HOSTED_URL};
use mosh_security::origins::{Origin, Origins};
use mosh_security::profile::{
    client_ip, is_loopback_bind, same_origin, Declaration, Profile, Runtime,
};

fn origins(list: &str) -> Origins {
    Origins::parse(list).expect("a valid allow-list")
}

// ---------------------------------------------------------------- origins

#[test]
fn only_the_listed_origin_is_permitted() {
    let allowed = origins("https://desk.example");
    assert!(allowed.permits(Some("https://desk.example")));
    // The two look-alikes that matter: a suffix, and a prefixed subdomain.
    assert!(!allowed.permits(Some("https://desk.example.evil.com")));
    assert!(!allowed.permits(Some("https://evil.desk.example")));
    assert!(!allowed.permits(Some("http://desk.example")), "scheme matters");
    assert!(!allowed.permits(Some("https://desk.example:3000")), "port matters");
}

#[test]
fn the_scheme_and_host_compare_without_case_but_the_port_does_not() {
    let allowed = origins("https://desk.example");
    assert!(allowed.permits(Some("HTTPS://DESK.EXAMPLE")));
    let with_port = origins("https://desk.example:8443");
    assert!(with_port.permits(Some("https://desk.example:8443")));
    assert!(!with_port.permits(Some("https://desk.example")));
}

#[test]
fn a_wildcard_is_refused_by_the_parser() {
    let problem = Origins::parse("https://desk.example, *").expect_err("a wildcard is refused");
    assert!(problem.contains("wildcard"), "the reason names the problem: {problem}");
    assert!(Origin::parse("*").is_err());
}

#[test]
fn a_url_a_bare_host_and_credentials_are_all_refused() {
    for bad in [
        "https://desk.example/app",
        "https://desk.example?x=1",
        "https://desk.example#top",
        "https://user:secret@desk.example",
        "desk.example",
        "ftp://desk.example",
        "https://",
    ] {
        assert!(Origin::parse(bad).is_err(), "{bad} must not be storable as an origin");
    }
}

#[test]
fn a_missing_or_null_origin_is_a_same_origin_request() {
    let allowed = origins("https://desk.example");
    assert!(allowed.permits(None), "a non-browser or same-origin caller sends no Origin");
    assert!(allowed.permits(Some("null")), "the opaque origin is what a sandboxed frame sends");
    assert!(allowed.permits(Some("  ")));
    assert_eq!(allowed.allow_origin(Some("null")), None, "nothing to echo");
    assert_eq!(allowed.allow_origin(None), None);
}

#[test]
fn a_malformed_origin_header_is_refused_rather_than_forgiven() {
    let allowed = origins("https://desk.example");
    assert!(!allowed.permits(Some("not an origin")));
    assert!(!allowed.permits(Some("https://desk.example/app")));
    assert_eq!(allowed.allow_origin(Some("not an origin")), None);
}

#[test]
fn the_echoed_origin_is_the_parsed_one_not_the_raw_header() {
    let allowed = origins("https://desk.example:443");
    let echoed = allowed.allow_origin(Some("HTTPS://Desk.Example:443"));
    assert_eq!(echoed.as_deref(), Some("https://desk.example:443"));
}

#[test]
fn duplicates_collapse_and_every_bad_entry_is_reported() {
    assert_eq!(origins("https://a.example, https://a.example").origins().len(), 1);
    let problem = Origins::parse("* , https://b.example/app").expect_err("both are invalid");
    assert!(problem.contains("wildcard"), "{problem}");
    assert!(problem.contains("b.example"), "the second problem is reported too: {problem}");
}

#[test]
fn loopback_and_local_names_are_recognised_as_not_public() {
    let local_origins = [
        "http://localhost:3000",
        "http://127.0.0.1:8080",
        "http://[::1]:3000",
        "http://desk.local",
    ];
    for local in local_origins {
        assert!(Origin::parse(local).expect("valid").is_local(), "{local}");
    }
    assert!(!Origin::parse("https://desk.example").expect("valid").is_local());
}

#[test]
fn an_empty_allow_list_is_a_warning_only_where_it_is_suspicious() {
    assert!(origins("").is_empty());
    assert!(origins("  , ").is_empty());
    assert!(origins("").warning(false).is_some(), "hosted with no origins is worth a warning");
    assert!(origins("").warning(true).is_none(), "a local desk is fine with no list");
    assert!(origins("https://a.example").warning(false).is_none());
}

// ---------------------------------------------------------------- profile

#[test]
fn only_a_loopback_bind_counts_as_local() {
    for local in ["", "127.0.0.1", "::1", "[::1]", "localhost", " 127.0.0.1 "] {
        assert!(is_loopback_bind(local), "{local:?} is loopback");
    }
    for reachable in ["0.0.0.0", "::", "192.168.1.10", "10.0.0.5", "mosh.example", "[::]"] {
        assert!(!is_loopback_bind(reachable), "{reachable:?} is reachable from the network");
    }
}

fn declaration(bind: &str) -> Declaration {
    Declaration {
        bind: bind.to_string(),
        port: 8080,
        auth_disabled: false,
        origins: Ok(origins("")),
        trusted_proxy: false,
    }
}

#[test]
fn the_hosted_address_is_allowed_without_being_configured_again() {
    // A fresh deployment must not fail its first sign-in because nobody restated the product's
    // own address in an environment file.
    let defaults = origins_with_builtins(None, true).expect("the built-in origin parses");
    assert!(defaults.permits(Some(HOSTED_URL)), "{HOSTED_URL} is this build's address");
    assert!(!defaults.permits(Some("https://mosh-workforce.vercel.app.evil.example")));
    assert!(!defaults.permits(Some("https://vercel.app")), "the suffix is not an origin");

    // The operator's own list still applies, and a duplicate is one entry, not an error.
    let both = origins_with_builtins(Some(&format!("https://desk.example,{HOSTED_URL}")), true)
        .expect("valid");
    assert!(both.permits(Some("https://desk.example")));
    assert_eq!(both.origins().len(), 3, "the page and the workspace are both known");

    // A fork deployed under another name must be able to say so and mean it.
    let own_only = origins_with_builtins(Some("https://other.example"), false).expect("valid");
    assert!(!own_only.permits(Some(HOSTED_URL)));
}

#[test]
fn authentication_cannot_be_switched_off_on_a_public_bind() {
    let mut public = declaration("0.0.0.0");
    public.auth_disabled = true;
    let refusal = Runtime::declare(public).expect_err("this must not start");
    assert!(refusal.0.contains("MOSH_AUTH_DISABLED"), "{}", refusal.0);
    assert!(refusal.0.contains("8080"), "the message names the port: {}", refusal.0);

    let mut local = declaration("127.0.0.1");
    local.auth_disabled = true;
    let runtime = Runtime::declare(local).expect("loopback may run without accounts");
    assert_eq!(runtime.profile, Profile::Local);
}

#[test]
fn a_public_process_refuses_a_plaintext_remote_origin() {
    let mut hosted = declaration("0.0.0.0");
    hosted.origins = Ok(origins("http://desk.example"));
    let refusal = Runtime::declare(hosted).expect_err("a token over http is a token in transit");
    assert!(refusal.0.contains("https"), "{}", refusal.0);

    // A local origin stays allowed: a developer's desk talks to a brain on another port.
    let mut hosted = declaration("0.0.0.0");
    hosted.origins = Ok(origins("http://localhost:3000, https://desk.example"));
    assert!(Runtime::declare(hosted).is_ok());
}

#[test]
fn a_bad_allow_list_refuses_to_start_and_names_the_variable() {
    let mut broken = declaration("0.0.0.0");
    broken.origins = Err("a wildcard origin is not allowed".to_string());
    let refusal = Runtime::declare(broken).expect_err("a broken allow-list is not a default");
    assert!(refusal.0.contains("MOSH_ALLOWED_ORIGINS"), "{}", refusal.0);
}

#[test]
fn the_runtime_reports_what_an_operator_should_see_once() {
    let runtime = Runtime::declare(declaration("0.0.0.0")).expect("valid");
    assert_eq!(runtime.profile, Profile::Hosted);
    let warnings = runtime.warnings();
    assert!(
        warnings.iter().any(|warning| warning.contains("MOSH_ALLOWED_ORIGINS")),
        "{warnings:?}"
    );
    assert!(warnings.iter().any(|warning| warning.contains("proxy")), "{warnings:?}");

    let local = Runtime::declare(declaration("127.0.0.1")).expect("valid");
    assert_eq!(local.profile, Profile::Local);
    assert!(local.warnings().is_empty(), "{:?}", local.warnings());
}

#[test]
fn the_environment_is_read_without_asserting_a_mode() {
    let read = |name: &str| match name {
        "BIND" => Some("0.0.0.0".to_string()),
        "PORT" => Some("9000".to_string()),
        "MOSH_ALLOWED_ORIGINS" => Some("https://desk.example".to_string()),
        "MOSH_BEHIND_PROXY" => Some("1".to_string()),
        _ => None,
    };
    let runtime = Runtime::from_env(read).expect("valid");
    assert!(runtime.is_hosted());
    assert!(runtime.trusted_proxy);
    assert!(runtime.warnings().iter().all(|warning| !warning.contains("proxy")));
}

#[test]
fn same_origin_compares_the_host_and_the_effective_port() {
    let default_port = Origin::parse("https://desk.example").expect("valid");
    assert!(same_origin(&default_port, "desk.example"), "no port means the scheme default");
    assert!(same_origin(&default_port, "desk.example:443"), "443 is what https implies");
    assert!(!same_origin(&default_port, "desk.example:3000"), "a different host:port");
    // The same host on http is a different origin, even though neither names a port.
    assert!(!same_origin(&default_port, "desk.example:80"));

    let explicit = Origin::parse("http://localhost:3000").expect("valid");
    assert!(same_origin(&explicit, "localhost:3000"));
    assert!(!same_origin(&explicit, "localhost"), "http implies 80, not 3000");

    let plain = Origin::parse("http://localhost").expect("valid");
    assert!(same_origin(&plain, "localhost"));
    assert!(same_origin(&plain, "localhost:80"));
    assert!(!same_origin(&plain, "localhost:443"));

    // A bracketed IPv6 host is not split on its own colons.
    let v6 = Origin::parse("http://[::1]:3000").expect("valid");
    assert!(same_origin(&v6, "[::1]:3000"));
}

#[test]
fn the_forwarded_address_is_a_claim_and_needs_a_declared_proxy() {
    // Without a declared proxy the header is ignored: otherwise one client becomes many.
    assert_eq!(client_ip(Some("203.0.113.9"), Some("1.2.3.4"), false), "203.0.113.9");
    // With one, the rightmost entry is the address the proxy saw.
    assert_eq!(client_ip(Some("10.0.0.2"), Some("1.2.3.4, 203.0.113.9"), true), "203.0.113.9");
    // A client-supplied spoof to the left is not the answer.
    assert_eq!(
        client_ip(Some("10.0.0.2"), Some("spoofed.example, 198.51.100.7"), true),
        "198.51.100.7"
    );
    // Junk falls back to what we observed rather than creating a shared key.
    assert_eq!(client_ip(Some("10.0.0.2"), Some("not-an-address"), true), "10.0.0.2");
    assert_eq!(client_ip(Some("10.0.0.2"), None, true), "10.0.0.2");
    assert_eq!(client_ip(None, None, true), "unknown");
}
