//! The `Host` header, and why trusting it is the same as trusting the attacker.
//!
//! Each test below names a concrete attack. The first is the one that matters: before this
//! module existed, a write was allowed whenever the browser's `Origin` host matched the
//! request's `Host` header — which an attacker controls by pointing their own DNS name at
//! this server. Every assertion here would have passed on a server with that hole open,
//! because the hole was that both values came from the attacker.

use mosh_security::hosts::Hosts;

fn public_hosts(declared: &str) -> Hosts {
    Hosts::new("0.0.0.0", 8080, declared)
}

// ------------------------------------------------------- the rebinding attack

#[test]
fn a_dns_name_pointed_at_our_ip_is_refused_on_a_public_bind() {
    let hosts = public_hosts("mosh.example");
    // The attacker's DNS record resolves to this server; the browser dutifully sends both
    // headers naming the attacker's host. The old check saw them agree and allowed the write.
    assert!(!hosts.permits(Some("rebind.evil:8080")));
    assert!(!hosts.permits(Some("rebind.evil")));
    // ...and the real deployment still works.
    assert!(hosts.permits(Some("mosh.example")));
    assert!(hosts.permits(Some("mosh.example:8080")));
}

#[test]
fn a_suffix_of_an_allowed_name_is_not_allowed() {
    let hosts = public_hosts("mosh.example");
    // The classic substring mistake: `evil-mosh.example` contains `mosh.example`, and
    // `mosh.example.evil.com` ends with it. Neither is a name we answer to.
    assert!(!hosts.permits(Some("evil-mosh.example")));
    assert!(!hosts.permits(Some("mosh.example.evil.com")));
    assert!(!hosts.permits(Some("notmosh.example")));
    assert!(hosts.permits(Some("mosh.example")));
}

#[test]
fn a_missing_host_header_is_refused_on_a_public_bind() {
    // HTTP/1.1 requires Host. A request without one is either broken or probing.
    assert!(!public_hosts("mosh.example").permits(None));
    assert!(!public_hosts("mosh.example").permits(Some("")));
    assert!(!public_hosts("mosh.example").permits(Some("   ")));
}

#[test]
fn host_names_are_case_insensitive_and_ignore_a_trailing_dot() {
    // DNS is case-insensitive and a fully-qualified name carries a trailing dot. Refusing
    // `Mosh.Example.` would break a legitimate deployment to no benefit.
    let hosts = public_hosts("mosh.example");
    assert!(hosts.permits(Some("MOSH.EXAMPLE")));
    assert!(hosts.permits(Some("Mosh.Example.")));
    assert!(hosts.permits(Some("mosh.example.:8080")));
}

#[test]
fn the_loopback_and_literal_names_always_answer() {
    // Whatever the operator declared, the names this process certainly has are answers.
    let hosts = public_hosts("");
    assert!(hosts.permits(Some("localhost")));
    assert!(hosts.permits(Some("localhost:8080")));
    assert!(hosts.permits(Some("127.0.0.1:8080")));
    assert!(hosts.permits(Some("[::1]:8080")));
}

#[test]
fn a_concrete_bind_address_is_an_answer() {
    // Binding a LAN address means that address reaches us.
    let hosts = Hosts::new("192.168.1.20", 3000, "");
    assert!(hosts.permits(Some("192.168.1.20:3000")));
    assert!(hosts.permits(Some("192.168.1.20")));
    // But not the wildcard, which is not a name anyone types.
    assert!(!hosts.permits(Some("0.0.0.0:3000")));
}

#[test]
fn a_wildcard_bind_does_not_accept_the_wildcard_address() {
    // `0.0.0.0` is a bind instruction, not an address a client can be talking to.
    let hosts = public_hosts("mosh.example");
    assert!(!hosts.permits(Some("0.0.0.0:8080")));
    assert!(!hosts.permits(Some("[::]")));
}

// ------------------------------------------------------------- the loopback exception

#[test]
fn a_loopback_bind_accepts_any_name_because_the_port_is_unreachable() {
    // A process bound to 127.0.0.1 cannot be reached by DNS rebinding: the attacker's page
    // runs in a browser on the operator's machine either way, and the operator's own
    // /etc/hosts is not a boundary worth defending. Refusing names here would break local
    // development for no gain.
    let hosts = Hosts::new("127.0.0.1", 3000, "");
    assert!(hosts.permits(Some("anything.at.all:3000")));
    assert!(hosts.permits(None));
    assert!(Hosts::new("::1", 3000, "").permits(Some("whatever")));
    assert!(Hosts::new("localhost", 3000, "").permits(Some("whatever")));
}

// ---------------------------------------------------------------- origin parsing

#[test]
fn an_origin_contributes_only_its_host() {
    assert_eq!(
        Hosts::origin_host("https://mosh.example/app?q=1"),
        Some("mosh.example".to_string())
    );
    assert_eq!(
        Hosts::origin_host("http://127.0.0.1:3000"),
        Some("127.0.0.1:3000".to_string())
    );
}

#[test]
fn a_non_http_origin_is_not_a_browser_origin() {
    for raw in ["file:///etc/passwd", "null", "", "javascript:alert(1)", "data:text/html,x"] {
        assert_eq!(Hosts::origin_host(raw), None, "{raw} must not parse as an origin");
    }
}

#[test]
fn userinfo_in_an_origin_is_refused_rather_than_stripped() {
    // `https://mosh.example@evil.com` is a host of `evil.com` with a misleading prefix. A
    // parser that stripped userinfo would read the name the attacker wants us to read.
    assert_eq!(Hosts::origin_host("https://mosh.example@evil.com"), None);
}

#[test]
fn the_permitted_names_are_listed_for_the_log_line() {
    let hosts = Hosts::new("0.0.0.0", 8080, "mosh.example, desk.example:8080");
    let names = hosts.names();
    assert!(names.contains(&"mosh.example".to_string()));
    assert!(names.contains(&"desk.example:8080".to_string()));
    // Sorted, so a log reader can diff two runs.
    assert_eq!(names, {
        let mut sorted = names.clone();
        sorted.sort();
        sorted
    });
}

#[test]
fn a_hosted_instance_answers_to_its_own_deployed_name() {
    // Origin and Host are two lists, and a deployment needs the name in both. Allowing the
    // origin alone produces a server that sends CORS permission and then answers 421 to its own
    // hostname — which looks exactly like a broken sign-in from the outside.
    let hosts = Hosts::with_builtins("0.0.0.0", 8080, "", true);
    assert!(hosts.permits(Some("mosh-workforce.onrender.com")));
    assert!(hosts.permits(Some("mosh-workforce.onrender.com:8080")));
    // Being on the list does not make neighbouring names acceptable.
    assert!(!hosts.permits(Some("mosh-workforce.onrender.com.evil.example")));
    assert!(!hosts.permits(Some("evil.example")));

    // A fork deployed under another name turns the built-ins off and declares its own.
    let fork = Hosts::with_builtins("0.0.0.0", 8080, "mosh.example", false);
    assert!(!fork.permits(Some("mosh-workforce.onrender.com")));
    assert!(fork.permits(Some("mosh.example")));
}

// ------------------------------------------------ the origin check is not the Host check

#[test]
fn a_loopback_bind_still_refuses_a_foreign_origin() {
    // This is the regression that shipped for one round and would have re-opened CSRF on every
    // local install. `permits` tolerates any name on a loopback bind because the port is
    // unreachable from the network; `permits_origin` must not, because the browser showing the
    // evil page is on the operator's own machine and *can* reach 127.0.0.1.
    //
    // A server that accepted the first answer for the second question allowed
    // `POST /api/desk/chats` with `Origin: https://evil.example` — a 200, and a new chat.
    let hosts = Hosts::new("127.0.0.1", 3000, "");
    assert!(hosts.permits(Some("anything.at.all")), "the Host exemption is expected");
    assert!(!hosts.permits_origin(Some("evil.example")), "but a foreign page may not write");
    assert!(!hosts.permits_origin(Some("evil.example:3000")));
    assert!(!hosts.permits_origin(None));
    // The desk's own pages still may.
    assert!(hosts.permits_origin(Some("localhost:3000")));
    assert!(hosts.permits_origin(Some("127.0.0.1:3000")));
}

#[test]
fn a_rebound_name_is_refused_as_an_origin_on_a_public_bind_too() {
    // The second half of the rebinding attack: even if the Host were tolerated, the Origin
    // names the attacker and must be refused.
    let hosts = public_hosts("mosh.example");
    assert!(!hosts.permits_origin(Some("rebind.evil:8080")));
    assert!(hosts.permits_origin(Some("mosh.example:8080")));
}
