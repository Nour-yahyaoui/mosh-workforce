//! Where this process is allowed to exist: on a developer's machine, or on the internet.
//!
//! The distinction is not decoration. Two configurations are load-bearing unsafe and are
//! only correct on a machine nobody else can reach: authentication switched off, and a
//! server bound to every interface. Either alone is defensible; together, on a public host,
//! they hand out an anonymous workspace with the operator's provider keys behind it.
//!
//! So the mode is *derived*, not asserted. There is no `MOSH_ENV=production` to forget to
//! set: if the process is reachable from outside loopback, it is production, and production
//! refuses the unsafe combinations.

use std::fmt;

use crate::origins::Origin;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// Bound to loopback: the machine's own user is the only caller.
    Local,
    /// Reachable beyond loopback: treat every request as hostile.
    Hosted,
}

impl Profile {
    pub fn id(self) -> &'static str {
        match self {
            Profile::Local => "local",
            Profile::Hosted => "hosted",
        }
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.id())
    }
}

/// What the process was told about itself. All of it comes from the environment; none of it
/// is guessed.
pub struct Declaration {
    /// `BIND`, as the server will pass it to `bind()`. Empty means "the loopback default".
    pub bind: String,
    /// `PORT`, as the operator wrote it.
    pub port: u16,
    /// `MOSH_AUTH_DISABLED`.
    pub auth_disabled: bool,
    /// `MOSH_ALLOWED_ORIGINS`, parsed.
    pub origins: Result<crate::Origins, String>,
    /// `MOSH_BEHIND_PROXY` — the terminating proxy is trusted to overwrite
    /// `X-Forwarded-For`, so rate limiting keys on the client address it reports.
    pub trusted_proxy: bool,
}

/// A configuration that must not start. The message is for the operator's terminal and says
/// what to change, because a refused start with no reason gets retried with the check
/// deleted.
#[derive(Debug, PartialEq, Eq)]
pub struct Refusal(pub String);

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for Refusal {}

/// The resolved decision. Printable, because both a `log::info!` line and a failing assertion
/// want to show it; `Origins` prints as a list rather than a struct dump.
#[derive(Debug)]
pub struct Runtime {
    pub profile: Profile,
    pub origins: crate::Origins,
    pub trusted_proxy: bool,
}

impl Runtime {
    pub fn declare(declaration: Declaration) -> Result<Self, Refusal> {
        let profile = match is_loopback_bind(&declaration.bind) {
            true => Profile::Local,
            false => Profile::Hosted,
        };
        let origins = declaration
            .origins
            .map_err(|problem| Refusal(format!("MOSH_ALLOWED_ORIGINS is invalid: {problem}")))?;

        if profile == Profile::Hosted {
            if declaration.auth_disabled {
                return Err(Refusal(format!(
                    "MOSH_AUTH_DISABLED=1 with BIND={} would serve an anonymous workspace to \
                     anyone who can reach port {}: unset MOSH_AUTH_DISABLED, or bind 127.0.0.1",
                    declaration.bind, declaration.port
                )));
            }
            for origin in origins.origins() {
                if origin.scheme() == "http" && !origin.is_local() {
                    return Err(Refusal(format!(
                        "origin {origin} is plain http but this process is reachable from the \
                         network: a bearer token sent to it is readable in transit. Use https \
                         at the proxy, or list the local origin only"
                    )));
                }
            }
        }
        Ok(Self { profile, origins, trusted_proxy: declaration.trusted_proxy })
    }

    /// Read the same decision from the environment, naming each variable it used.
    pub fn from_env(read: impl Fn(&str) -> Option<String>) -> Result<Self, Refusal> {
        let bind = read("BIND").unwrap_or_default();
        let port = read("PORT").and_then(|value| value.parse().ok()).unwrap_or(8080);
        Self::declare(Declaration {
            bind,
            port,
            auth_disabled: read("MOSH_AUTH_DISABLED").as_deref() == Some("1"),
            // The operator's list plus the address this build already knows. Disabled only by
            // an explicit `MOSH_NO_BUILTIN_ORIGINS=1`, which a fork under another name wants.
            origins: crate::deployment::origins_with_builtins(
                read("MOSH_ALLOWED_ORIGINS").as_deref(),
                crate::deployment::builtins_enabled(&read),
            ),
            trusted_proxy: read("MOSH_BEHIND_PROXY").as_deref() == Some("1"),
        })
    }

    pub fn is_hosted(&self) -> bool {
        self.profile == Profile::Hosted
    }

    /// `warn` lines worth printing once at startup. Not errors: a process can be correct and
    /// still be worth a warning.
    pub fn warnings(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        if let Some(warning) = self.origins.warning(self.profile == Profile::Local) {
            warnings.push(warning.to_string());
        }
        if self.profile == Profile::Hosted && !self.trusted_proxy {
            warnings.push(
                "no trusted proxy is declared: a per-client rate limit will key on the proxy's \
                 address and rate-limit every client as one"
                    .to_string(),
            );
        }
        warnings
    }
}

/// Is this bind address reachable only from the machine itself?
///
/// An unset `BIND` is the caller's loopback default, and every spelling of loopback counts.
/// Anything else — including `0.0.0.0`, `::`, a hostname, a LAN address — is reachable, and
/// the honest reading of an address we cannot classify is "reachable".
pub fn is_loopback_bind(bind: &str) -> bool {
    let bind = bind.trim();
    if bind.is_empty() {
        return true;
    }
    // A bracketed or bare IPv6 literal, or an IPv4 literal.
    let host = bind.strip_prefix('[').and_then(|rest| rest.split(']').next()).unwrap_or(bind);
    match host.parse::<std::net::IpAddr>() {
        Ok(address) => address.is_loopback(),
        Err(_) => host == "localhost",
    }
}

/// Is this origin the one a browser is actually talking to, given the host it asked for?
/// Used to decide whether a request needs CORS permission at all.
pub fn same_origin(origin: &Origin, request_host: &str) -> bool {
    let request_host = request_host.trim();
    let (host, port) = match request_host.rsplit_once(':') {
        // A bracketed IPv6 literal keeps its colons; only a trailing `:digits` is a port.
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) && !port.is_empty() => {
            (host, port.parse::<u16>().ok())
        }
        _ => (request_host, None),
    };
    if origin.host() != host.to_ascii_lowercase() {
        return false;
    }
    // An absent port means "the default for this scheme", not "any port". `https://desk.example`
    // and `desk.example:443` are one origin; `https://desk.example:8443` is a different one.
    let implied = default_port(origin.scheme());
    let requested = port.or(implied);
    origin.port().or(implied) == requested
}

/// The port a scheme implies when a URL leaves it out.
fn default_port(scheme: &str) -> Option<u16> {
    match scheme {
        "http" => Some(80),
        "https" => Some(443),
        _ => None,
    }
}

/// The address a per-client limit should key on.
///
/// `X-Forwarded-For` is a **claim**, not a fact: anyone can send it, and keying a limit on a
/// header the client controls turns the limiter into a way to hand yourself unlimited distinct
/// identities. So the forwarded value is read only when the operator has declared that a
/// proxy they control terminates in front of this process and rewrites it.
///
/// The value is read from the **right**, because a proxy appends the address it saw; everything
/// further left may be client-supplied. A malformed or empty entry falls back to the address we
/// actually observe.
pub fn client_ip(peer: Option<&str>, forwarded_for: Option<&str>, trusted_proxy: bool) -> String {
    let observed = peer.unwrap_or("unknown").trim().to_string();
    if !trusted_proxy {
        return observed;
    }
    let Some(chain) = forwarded_for else {
        return observed;
    };
    match chain.rsplit(',').next().map(str::trim) {
        Some(candidate) if candidate.parse::<std::net::IpAddr>().is_ok() => candidate.to_string(),
        _ => observed,
    }
}
