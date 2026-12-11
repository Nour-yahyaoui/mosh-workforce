//! Where this build of Mosh is already known to live.
//!
//! A hosted Mosh is reachable at exactly one address, and that address ships with the binary. It
//! belongs here, in code, rather than in an environment file, because the person running the
//! hosted instance should not have to restate the product's own address before "Try Mosh" works
//! — and because an `.env` that must be edited before the first sign-in is an `.env` that is
//! wrong on every fresh deployment.
//!
//! What is listed here is **an origin, not a wildcard**. Each entry is exact, parsed by the same
//! [`Origin`](crate::Origin) parser as an operator's list, and compared with `==`. A hardcoded
//! origin grants a browser permission to *ask*; it never grants data: every route behind the
//! boundary still requires a bearer token or a sign-in session, and CORS is not authentication.
//!
//! Set `MOSH_NO_BUILTIN_ORIGINS=1` to serve only the operator's own list — the right choice for a
//! fork deployed under another name, where this product's address is somebody else's.

/// The address of this page. It is a static build served by Vercel from `web/`; it has no account
/// routes of its own, and it links to the workspace below.
pub const HOSTED_PAGE_URL: &str = "https://mosh-workforce.vercel.app";

/// The address of the hosted workspace: the Rust brain, which also mounts the desk's routes —
/// the agents, the files, the preview, and `/auth/login` → `/auth/callback`.
pub const HOSTED_URL: &str = "https://mosh-workforce.onrender.com";

/// Where that deployment receives its GitHub callback.
///
/// GitHub requires the callback to be registered exactly, so the value is fixed by the product
/// rather than derived per request. It is a default only: `GITHUB_REDIRECT_URI` overrides it,
/// which is what a fork under another hostname must do.
pub const HOSTED_GITHUB_CALLBACK: &str = "https://mosh-workforce.onrender.com/auth/github/callback";

/// The hosted desk's sign-in callback, allow-listed without an environment variable.
///
/// A desk served at the hosted workspace's address completes `/auth/login` here. It is an exact
/// URL, compared like every other entry; nothing is inferred from a `Host` header, and a desk on
/// any other origin still has to be listed by its operator.
pub const HOSTED_DESK_CALLBACK: &str = "https://mosh-workforce.onrender.com/auth/callback";

/// The workspace surface's sign-in callback, on a developer's machine.
///
/// `apps/workspace` is the surface people actually use; `make workspace` serves it on `:3200`, and
/// it signs in through its own `/signin/callback` rather than the desk's `/auth/callback`. That
/// address is as fixed as the hosted one — the port is in the `Makefile` — so it belongs here for
/// the same reason: a sign-in that only works once somebody has edited an environment variable is
/// a sign-in that is broken on every fresh checkout.
pub const LOCAL_WORKSPACE_CALLBACKS: &[&str] = &[
    "http://localhost:3200/signin/callback",
    "http://127.0.0.1:3200/signin/callback",
];

/// Loopback spellings a developer's desk uses, in both forms a browser can produce.
pub const LOCAL_DESK_CALLBACKS: &[&str] =
    &["http://localhost:3000/auth/callback", "http://127.0.0.1:3000/auth/callback"];

/// Every callback this build accepts without being configured.
///
/// One list, because the refusal names what it allows: three separate constants concatenated at
/// the call site is how an entry gets added in one place and left out of the error.
pub fn builtin_callbacks() -> impl Iterator<Item = &'static str> {
    [HOSTED_DESK_CALLBACK]
        .into_iter()
        .chain(LOCAL_DESK_CALLBACKS.iter().copied())
        .chain(LOCAL_WORKSPACE_CALLBACKS.iter().copied())
}

/// The origins this build knows without being told: the workspace, and the page that links to it.
/// The page makes no cross-origin calls today; naming it costs nothing and means a future fetch
/// from it is a decision already made rather than a bug discovered in production.
pub const BUILTIN_ORIGINS: &[&str] = &[HOSTED_URL, HOSTED_PAGE_URL];

/// The operator's list, plus the ones this build already knows, still all exact.
///
/// Duplicates are harmless: [`Origins`](crate::Origins) is a set of parsed values, so listing the
/// same origin both in code and in the environment yields one entry, not an error.
pub fn origins_with_builtins(
    configured: Option<&str>,
    include_builtins: bool,
) -> Result<crate::Origins, String> {
    let mut raw = configured.unwrap_or_default().trim().to_string();
    if include_builtins {
        for origin in BUILTIN_ORIGINS {
            if !raw.is_empty() {
                raw.push(',');
            }
            raw.push_str(origin);
        }
    }
    crate::Origins::parse(&raw)
}

/// `MOSH_NO_BUILTIN_ORIGINS`, read once. Absent means the built-in address is allowed.
pub fn builtins_enabled(read: impl Fn(&str) -> Option<String>) -> bool {
    read("MOSH_NO_BUILTIN_ORIGINS").as_deref().map(str::trim) != Some("1")
}
