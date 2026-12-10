//! The `Host` header is the request's weakest claim, and the one the browser trusts.
//!
//! Every cross-origin check in this workspace asks *"does the Origin the browser sent match
//! the Host it sent?"*. That question contains its own answer: an attacker who controls DNS
//! for `rebind.evil` points it at this server's address, the victim's browser connects, and
//! the browser now sends both `Host: rebind.evil` and `Origin: http://rebind.evil` — the two
//! agree perfectly. The comparison proves only that the attacker's page is on the attacker's
//! own host. It is a tautology dressed as a security check.
//!
//! The fix is to stop taking the Host header as a fact. [`Hosts`] is an exact allow-list of
//! the names this process answers to, learned from the bind address, the port, and what the
//! operator declared. A request whose `Host` is not on it is refused before any handler runs,
//! which turns rebinding from an attack into a 421.
//!
//! Two rules keep the list honest:
//!
//! - **Only what was configured is allowed.** `localhost` and the literal bind address are
//!   always answers, because those are the names this process genuinely has. A public
//!   deployment adds its real hostname with `MOSH_ALLOWED_HOSTS`.
//! - **A loopback bind is not a public deployment.** Binding `127.0.0.1` means only this
//!   machine can reach the port, so the desk accepts any host name there — a proxy or a
//!   custom DNS entry on the operator's own machine is their business, and rebinding a
//!   loopback port gains an attacker nothing they could not already do.

/// Are this build's deployed names allowed without the operator restating them?
///
/// Reads `MOSH_NO_BUILTIN_ORIGINS` once per call; a fork under another name sets it to `1` and
/// lists its own hosts instead.
fn builtins_allowed() -> bool {
    super::deployment::builtins_enabled(|name| std::env::var(name).ok())
}

/// The names a request's `Host` header may carry.
#[derive(Clone, Debug)]
pub struct Hosts {
    allowed: Vec<String>,
    /// True when the process is bound to a loopback address, where DNS rebinding cannot reach
    /// it from the network and the host name is therefore not a security boundary.
    loopback: bool,
}

impl Hosts {
    /// Build the list from the bind address, the port, and any operator-declared names.
    ///
    /// `bind` is the address the listener actually opened (`0.0.0.0`, `::`, `127.0.0.1`, or a
    /// concrete address). `declared` is the comma-separated `MOSH_ALLOWED_HOSTS`, each entry a
    /// bare host name or `host:port`.
    pub fn new(bind: &str, port: u16, declared: &str) -> Self {
        Self::with_builtins(bind, port, declared, true)
    }

    /// [`Hosts::new`], with the built-in deployment names optionally included.
    ///
    /// `include_deployment` exists so a test can describe a deployment without depending on the
    /// environment of the machine running the suite; production passes `true` through `new`.
    pub fn with_builtins(bind: &str, port: u16, declared: &str, include_deployment: bool) -> Self {
        let bind = bind.trim();
        let loopback = super::profile::is_loopback_bind(bind);

        let mut allowed: Vec<String> = Vec::new();
        // A name declared without a port is a name on every port this process serves, so the
        // qualified spelling is recorded too. A browser sends `Host: mosh.example:8080` when the
        // page behind a proxy is on a non-default port, and refusing that while accepting
        // `mosh.example` would refuse real traffic for a spelling difference.
        let mut push = |name: String| {
            let name = normalise(&name);
            if name.is_empty() {
                return;
            }
            let qualified = (!has_port(&name)).then(|| format!("{name}:{port}"));
            for candidate in std::iter::once(name).chain(qualified) {
                if !allowed.contains(&candidate) {
                    allowed.push(candidate);
                }
            }
        };

        // The names this process certainly has, whatever the operator configured.
        push("localhost".to_string());
        push(format!("localhost:{port}"));
        push("127.0.0.1".to_string());
        push(format!("127.0.0.1:{port}"));
        push("[::1]".to_string());
        push(format!("[::1]:{port}"));
        // A concrete bind address is reachable by that address.
        if !bind.is_empty() && bind != "0.0.0.0" && bind != "::" && bind != "[::]" {
            push(bind.to_string());
            push(format!("{bind}:{port}"));
        }

        for entry in declared.split(',') {
            push(entry.to_string());
        }

        // The address this build is deployed at, so a fresh hosted instance answers to its own
        // name without the operator restating it. Host and Origin are two different lists and
        // both have to contain it: naming the origin alone leaves a server that sends CORS
        // permission and then refuses the request with 421 for its own hostname.
        if include_deployment && builtins_allowed() {
            for origin in super::deployment::BUILTIN_ORIGINS {
                if let Ok(parsed) = super::Origin::parse(origin) {
                    push(parsed.host().to_string());
                }
            }
        }

        Self { allowed, loopback }
    }

    /// The names currently permitted. Sorted, for a log line an operator can read.
    pub fn names(&self) -> Vec<String> {
        let mut names = self.allowed.clone();
        names.sort();
        names
    }

    /// Is this request addressed to a name we answer to?
    ///
    /// A loopback bind accepts anything: the port is unreachable from the network, so the
    /// name carries no authority. Everything else must match exactly — no suffix matching,
    /// no `starts_with`. `rebind.evil` does not become acceptable because it ends in something
    /// that appears on the list, which is exactly the mistake a substring check makes.
    pub fn permits(&self, host: Option<&str>) -> bool {
        if self.loopback {
            return true;
        }
        let Some(raw) = host else {
            // HTTP/1.1 requires a Host header. Its absence is not a name we know.
            return false;
        };
        let candidate = normalise(raw);
        if candidate.is_empty() {
            return false;
        }
        self.allowed.iter().any(|name| name == &candidate)
    }

    /// Is this the host of a page that this server is willing to accept a write from?
    ///
    /// **Strict, always** — the loopback exemption in [`Hosts::permits`] does not apply here, and
    /// the difference is load-bearing. The two questions are not the same one:
    ///
    /// - [`Hosts::permits`] asks "was this request addressed to me?", and a loopback bind may
    ///   answer "close enough" because an unreachable port is not worth a spelling argument.
    /// - This asks "is the page that sent this a page I serve?", and a browser on the operator's
    ///   machine can be showing *any* page. `Origin: https://evil.example` from a loopback-bound
    ///   server is a malicious tab posting to a local service — the oldest CSRF there is.
    ///
    /// DNS rebinding is the same attack with a different first step: the attacker's name resolves
    /// to this machine, the browser connects to `127.0.0.1`, and the `Host` header names the
    /// attacker. Tolerating that `Host` is only safe *because* this function still refuses the
    /// attacker's `Origin`. Remove one and the other stops holding.
    pub fn permits_origin(&self, origin_host: Option<&str>) -> bool {
        let Some(raw) = origin_host else {
            return false;
        };
        let candidate = normalise(raw);
        !candidate.is_empty() && self.allowed.iter().any(|name| name == &candidate)
    }

    /// The host of an `Origin` header, reduced for comparison, or `None` when it is not a URL.
    ///
    /// This is what a cross-origin write check should compare against [`Hosts::permits`]
    /// rather than against the request's own `Host` header.
    pub fn origin_host(origin: &str) -> Option<String> {
        let (scheme, rest) = origin.trim().split_once("://")?;
        if !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") {
            return None;
        }
        let authority = rest.split('/').next()?;
        if authority.is_empty() || authority.contains('@') {
            // Userinfo in an origin is not a browser origin; refuse rather than strip it.
            return None;
        }
        Some(normalise(authority))
    }
}

/// Does this already carry a port? An IPv6 literal's own colons do not count, which is why the
/// suffix has to be numeric rather than merely present.
fn has_port(name: &str) -> bool {
    matches!(name.rsplit_once(':'),
        Some((host, port)) if !host.is_empty() && port.chars().all(|c| c.is_ascii_digit()))
}

/// One spelling for every name, so a comparison never depends on how it was written.
///
/// The host is lowercased and its trailing dot removed **before** the port is separated, because
/// `mosh.example.:8080` is a fully-qualified name with a port and `mosh.example:8080` is not a
/// name that ends in a dot. Normalising after the split leaves the dot in place and the two never
/// compare equal — which is how a legitimate request was refused when this was first written.
fn normalise(raw: &str) -> String {
    let name = raw.trim().to_ascii_lowercase();
    match name.rsplit_once(':') {
        // An IPv6 literal keeps its brackets and its own colons; only the port comes off.
        Some((host, port)) if !host.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => {
            match host.trim_end_matches('.') {
                "" => format!("{host}:{port}"),
                trimmed => format!("{trimmed}:{port}"),
            }
        }
        _ => name.trim_end_matches('.').to_string(),
    }
}
