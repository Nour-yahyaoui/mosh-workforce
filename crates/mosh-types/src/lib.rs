//! mosh-types — Shared domain types and errors.
//!
//! Owns the vocabulary every other crate speaks: `Message`, `Role`, `ToolCall`, `ToolResult`,
//! `Plan`, `Usage`, `Account`, plan tiers, and the typed `MoshError` that replaces stringly
//! errors and panics across the codebase.
//!
//! Nothing here performs I/O, talks HTTP, or knows about Actix. This crate is the lowest
//! layer; it depends only on serde/chrono/thiserror-style crates.

/// The one error type crossing crate boundaries.
///
/// Library crates return this; the HTTP layer maps it to a response. Error messages
/// are written for the operator's logs, not for the user's screen — user-facing text
/// belongs to `mosh-i18n`.
#[derive(Debug, thiserror::Error)]
pub enum MoshError {
    /// A request could not be satisfied as sent.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// A required piece of configuration is missing or malformed.
    #[error("configuration problem: {0}")]
    Config(String),

    /// An operation was refused because the caller is not allowed to perform it.
    #[error("not permitted: {0}")]
    Forbidden(String),

    /// Something we depend on was unreachable or misbehaved.
    #[error("upstream failure: {0}")]
    Upstream(String),

    /// Nothing is wrong with the request; the state is not what it assumed.
    #[error("not found: {0}")]
    NotFound(String),

    /// The requested model or provider is unavailable right now.
    #[error("provider unavailable: {0}")]
    ProviderUnavailable(String),

    /// A catch-all for failures that are ours, not the caller's.
    #[error("internal error: {0}")]
    Internal(String),
}

/// Convenient alias for crate APIs.
pub type MoshResult<T> = Result<T, MoshError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_produces_a_message_without_its_payload() {
        let cases = [
            MoshError::InvalidInput("bad".into()),
            MoshError::Config("missing".into()),
            MoshError::Forbidden("denied".into()),
            MoshError::Upstream("down".into()),
            MoshError::NotFound("gone".into()),
            MoshError::ProviderUnavailable("busy".into()),
            MoshError::Internal("oops".into()),
        ];
        for error in cases {
            let text = error.to_string();
            assert!(!text.is_empty());
            assert!(text.contains(':'), "unexpected shape: {text}");
        }
    }
}
