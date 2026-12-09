//! An exact, normalised allow-list of browser origins.

use std::fmt;

/// A browser origin reduced to the three parts that matter, so two spellings of the same
/// origin compare equal.
///
/// The rules, each of which exists because the obvious alternative is a bug:
///
/// - **Scheme and host are lowercased.** `https://Desk.Example` and `https://desk.example`
///   are the same origin to a browser.
/// - **A path, query, fragment, username or password makes the value invalid** — those are
///   URLs, not origins. Accepting one would silently never match.
/// - **The wildcard is rejected by the parser, not special-cased in the matcher.** If `*`
///   were storable, some later caller would find a reason to store it.
/// - A URL without a scheme is rejected: `desk.example` is a host, and guessing `https` is
///   how a production allow-list accidentally permits plaintext.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    scheme: String,
    host: String,
    port: Option<u16>,
}

impl Origin {
    /// Parse one origin. `https://desk.example` and `http://localhost:3000` are valid;
    /// `https://desk.example/app`, `*`, `desk.example` and `https://user@desk.example` are
    /// not.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err("an origin cannot be empty".to_string());
        }
        if raw == "*" {
            return Err(
                "a wildcard origin is not allowed: list each browser origin exactly".to_string(),
            );
        }
        let (scheme, rest) = raw
            .split_once("://")
            .ok_or_else(|| format!("{raw}: an origin needs a scheme, e.g. https://desk.example"))?;
        let scheme = scheme.to_ascii_lowercase();
        if scheme != "http" && scheme != "https" {
            return Err(format!("{raw}: only http and https origins are allowed"));
        }
        if rest.is_empty() {
            return Err(format!("{raw}: an origin needs a host"));
        }
        if rest.contains('/') || rest.contains('?') || rest.contains('#') {
            return Err(format!(
                "{raw}: an origin has no path, query or fragment — that is a URL"
            ));
        }
        if rest.contains('@') {
            return Err(format!("{raw}: an origin has no credentials"));
        }
        let (host, port) = match rest.rsplit_once(':') {
            // A bare IPv6 literal in brackets keeps its colon; only treat a trailing
            // `:digits` as a port.
            Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) && !port.is_empty() => {
                let port: u16 = port
                    .parse()
                    .map_err(|_| format!("{raw}: {port} is not a valid port"))?;
                (host, Some(port))
            }
            _ => (rest, None),
        };
        if host.is_empty() {
            return Err(format!("{raw}: an origin needs a host"));
        }
        Ok(Self { scheme, host: host.to_ascii_lowercase(), port })
    }

    pub fn scheme(&self) -> &str {
        &self.scheme
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> Option<u16> {
        self.port
    }

    /// Is this a loopback or local-network origin, and therefore not production?
    pub fn is_local(&self) -> bool {
        matches!(self.host.as_str(), "localhost" | "127.0.0.1" | "[::1]" | "0.0.0.0")

        // A `.local` name is never reachable from the public internet, so it cannot be the
        // origin of a hostile page. It is how a desk on a home network refers to itself.
        || self.host.ends_with(".local")
    }
}

impl fmt::Display for Origin {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.port {
            Some(port) => write!(formatter, "{}://{}:{}", self.scheme, self.host, port),
            None => write!(formatter, "{}://{}", self.scheme, self.host),
        }
    }
}

/// The exact origins a browser may issue account-bearing requests from.
///
/// Empty means "no cross-origin browser request is permitted", which is the correct default
/// for a server whose own pages are same-origin. A same-origin request carries `Origin` too
/// (browsers send it on POST), so the list must still name the desk's own origin when the
/// desk is served from something other than the brain.
#[derive(Clone, Debug, Default)]
pub struct Origins {
    allowed: Vec<Origin>,
}

impl Origins {
    /// Parse a comma-separated list, the way the environment passes it. Reports every bad
    /// entry at once: fixing an allow-list one failed start at a time is how an operator
    /// ends up disabling the check.
    pub fn parse(list: &str) -> Result<Self, String> {
        let mut allowed = Vec::new();
        let mut problems = Vec::new();
        for raw in list.split(',') {
            let raw = raw.trim();
            if raw.is_empty() {
                continue;
            }
            match Origin::parse(raw) {
                Ok(origin) => {
                    if !allowed.contains(&origin) {
                        allowed.push(origin);
                    }
                }
                Err(problem) => problems.push(problem),
            }
        }
        if problems.is_empty() {
            Ok(Self { allowed })
        } else {
            Err(problems.join("; "))
        }
    }

    /// Read `MOSH_ALLOWED_ORIGINS`. Absent or empty is a valid, strict configuration.
    pub fn from_env(value: Option<&str>) -> Result<Self, String> {
        Self::parse(value.unwrap_or_default())
    }

    pub fn is_empty(&self) -> bool {
        self.allowed.is_empty()
    }

    pub fn origins(&self) -> &[Origin] {
        &self.allowed
    }

    /// The decision for one request. `Origin` is the header the browser sent, when it sent
    /// one at all.
    ///
    /// - No header, or the opaque `null`: same-origin and non-browser callers. The rest of the
    ///   gate (a bearer token, a same-origin fetch check) is what authenticates those.
    /// - A header that parses and is listed exactly: permitted.
    /// - Anything else, including a parse failure: refused. A malformed `Origin` is a
    ///   deliberate act, not a typo to be forgiven.
    pub fn permits(&self, origin_header: Option<&str>) -> bool {
        let Some(raw) = origin_header else {
            return true;
        };
        let raw = raw.trim();
        if raw.is_empty() || raw == "null" {
            return true;
        }
        match Origin::parse(raw) {
            Ok(origin) => self.allowed.contains(&origin),
            Err(_) => false,
        }
    }

    /// The value to echo in `Access-Control-Allow-Origin`, or nothing when the request must
    /// not receive CORS permission.
    ///
    /// The echo is the *parsed* origin, never the raw header: reflecting an attacker's string
    /// back is the same grant with extra steps.
    pub fn allow_origin(&self, origin_header: Option<&str>) -> Option<String> {
        let raw = origin_header?.trim();
        if raw.is_empty() || raw == "null" {
            return None;
        }
        let origin = Origin::parse(raw).ok()?;
        self.allowed.contains(&origin).then(|| origin.to_string())
    }

    /// `warn` when the list is empty but the deployment is not local: every cross-origin
    /// browser request will be refused, which is safe and is usually a misconfiguration.
    pub fn warning(&self, local_only: bool) -> Option<&'static str> {
        (self.allowed.is_empty() && !local_only).then_some(
            "MOSH_ALLOWED_ORIGINS is empty: no cross-origin browser request will be allowed",
        )
    }
}
