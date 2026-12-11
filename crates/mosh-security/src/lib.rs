//! `mosh-security` — the decisions a request boundary has to make, as plain functions.
//!
//! Four questions live here, all of them answered without I/O so they can be tested
//! directly and reused by both servers:
//!
//! - **Where may a browser come from?** [`Origins`] is an exact allow-list. Cross-origin
//!   permission is a decision, not a wildcard: `Access-Control-Allow-Origin: *` alongside a
//!   bearer token means any page on the internet can spend the account it holds.
//! - **What may a response tell the browser to do?** [`headers`] is the header set that
//!   stops a page from being framed, sniffed, or executed with inline scripts.
//! - **How often may one caller ask for expensive work?** [`RateLimit`] is the sliding
//!   window. It is deliberately *not* the account's daily grant: the grant bounds spending,
//!   this bounds concurrency and abuse, and they are checked in different places.
//! - **What may this process do at all?** [`Runtime`] refuses a load-bearing unsafe
//!   combination at startup — a public bind is not the right place to discover that
//!   authentication was switched off.
//! - **Is the request even addressed to us?** [`Hosts`] is the `Host` header allow-list.
//!   Without it, "the Origin matches the Host" is a tautology an attacker satisfies with
//!   their own DNS name.
//! - **How are secrets compared?** [`secret`] — never with `==`. A comparison that stops at
//!   the first differing byte tells the caller how many bytes they got right.
//!
//! Doc comments here describe behaviour; every rule has a test in `tests/policy.rs`
//! written before the code it checks.
//!
//! **How this is wired in.** Rate limiting and request decoration have to happen *inside* the
//! Actix middleware chain, next to the session lookup, so the brain hands this crate the facts
//! and applies the answers here: it constructs one [`RateLimit`], calls
//! [`RateLimit::check`] with the caller key on each heavy request, and copies
//! [`headers::headers`] onto the response. No Actix type crosses this boundary, which is why
//! the rules can be tested without a server and reused by the desk.

pub mod deployment;
pub mod headers;
pub mod hosts;
pub mod origins;
pub mod profile;
pub mod rate_limit;
pub mod secret;

pub use deployment::{
    builtin_callbacks, builtins_enabled, origins_with_builtins, BUILTIN_ORIGINS,
    HOSTED_DESK_CALLBACK, HOSTED_GITHUB_CALLBACK, HOSTED_PAGE_URL, HOSTED_URL,
    LOCAL_DESK_CALLBACKS, LOCAL_WORKSPACE_CALLBACKS,
};
pub use headers::Header;
pub use hosts::Hosts;
pub use origins::{Origin, Origins};
pub use profile::{Profile, Runtime};
pub use rate_limit::{Limit, RateLimit, REFUSAL_CODE};
pub use secret::{bearer, equals, equals_configured};
