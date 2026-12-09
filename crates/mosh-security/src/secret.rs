//! Secret comparison.
//!
//! Every secret this project holds is compared somewhere: a webhook verify token against the
//! one WhatsApp was configured with, a bearer token against a session row, an owner key
//! against the wall's. `==` on two `String`s is the wrong comparison for all of them, and it
//! is the one the language makes effortless.
//!
//! `str`'s `PartialEq` compares a length first and then delegates to `memcmp`. The length part
//! is not the problem — it is public in every protocol here. `memcmp` is: it stops at the
//! first differing byte, so the time it takes says *how many leading bytes were right*. A
//! caller who can time that can recover a secret one byte at a time, using at most 256 guesses
//! per byte instead of 256^length.
//!
//! Over the public internet this was long dismissed as impractical. It is not impractical on
//! the same host or the same rack, and it becomes easy when the attacker can send thousands of
//! requests — which is exactly what our rate limiter is configured to allow for cheap routes.
//!
//! [`equals`] answers in time that depends only on the lengths, and treats a length mismatch as
//! an answer rather than an error: leaking "that was the wrong length" is the same leak in a
//! cheaper form.

use subtle::ConstantTimeEq;

/// Compare two secrets without letting the time taken reveal where they differ.
///
/// Returns true only when the byte strings are identical. The comparison touches every byte of
/// both inputs whenever their lengths match, and returns early only on length — a fact the
/// caller is already broadcasting by sending a token of that length.
pub fn equals(provided: &str, expected: &str) -> bool {
    let provided = provided.as_bytes();
    let expected = expected.as_bytes();
    // Length is not secret: an attacker who guesses 12 bytes has learned nothing they did not
    // already choose. `ConstantTimeEq` on unequal slices would panic, so this has to come first.
    if provided.len() != expected.len() {
        return false;
    }
    provided.ct_eq(expected).into()
}

/// Is the secret non-blank and equal to what was provided?
///
/// An unconfigured secret must never match. A blank expected value compares equal to a blank
/// probe under [`equals`], so every call site that reads a secret from the environment has to
/// answer that question, and it is the same question in all of them.
///
/// A value of nothing but whitespace counts as unconfigured. It cannot be a real token — nothing
/// issues one — and an operator who left `TOKEN="   "` in a `.env` meant to leave it empty.
/// Treating that as a secret would make a blank-ish probe authenticate against a deployment that
/// was merely misconfigured, which is the wrong way to be wrong.
pub fn equals_configured(provided: &str, expected: Option<&str>) -> bool {
    match expected {
        Some(expected) if !expected.trim().is_empty() => equals(provided, expected),
        _ => false,
    }
}

/// The `Authorization: Bearer …` token, if the header carries one.
///
/// Scheme matching is ASCII case-insensitive per RFC 7235 — `bearer` and `BEARER` are the same
/// scheme — but the token itself is compared exactly.
pub fn bearer(header: Option<&str>) -> Option<&str> {
    let header = header?.trim();
    let (scheme, token) = header.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let token = token.trim();
    (!token.is_empty()).then_some(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_secrets_match() {
        assert!(equals("correct-horse", "correct-horse"));
    }

    #[test]
    fn a_difference_anywhere_is_a_difference() {
        // First byte, middle, last: `memcmp` would stop at each in a different number of steps,
        // which is the observation this function exists to deny.
        assert!(!equals("Xorrect-horse", "correct-horse"));
        assert!(!equals("correcX-horse", "correct-horse"));
        assert!(!equals("correct-horsX", "correct-horse"));
    }

    #[test]
    fn a_prefix_is_not_a_match() {
        // The bug that a `starts_with` or a `slice` comparison would introduce.
        assert!(!equals("correct", "correct-horse"));
        assert!(!equals("correct-horse", "correct"));
    }

    #[test]
    fn the_empty_string_only_matches_itself() {
        assert!(equals("", ""));
        assert!(!equals("", "anything"));
        assert!(!equals("anything", ""));
    }

    #[test]
    fn multibyte_and_control_bytes_compare_as_bytes() {
        assert!(equals("clé-secrète", "clé-secrète"));
        assert!(!equals("clé-secrète", "cle-secrete"));
        assert!(equals("\u{0}\u{1}", "\u{0}\u{1}"));
        assert!(!equals("\u{0}\u{1}", "\u{0}\u{2}"));
    }

    #[test]
    fn an_unconfigured_secret_never_matches() {
        assert!(!equals_configured("", None));
        assert!(!equals_configured("anything", None));
        // The dangerous shape: both sides blank, which `equals` alone would accept.
        assert!(!equals_configured("", Some("")));
    }

    #[test]
    fn a_whitespace_only_secret_counts_as_unconfigured() {
        // `TOKEN="   "` in an env file is a token somebody left empty.
        assert!(!equals_configured("   ", Some("   ")));
        assert!(!equals_configured("", Some("   ")));
        assert!(!equals_configured("\t\n", Some("\t\n")));
    }

    #[test]
    fn a_secret_with_surrounding_space_is_still_a_secret() {
        // Padding inside a real token is part of it; only a *wholly* blank value is unset.
        assert!(equals_configured(" tok ", Some(" tok ")));
        assert!(!equals_configured("tok", Some(" tok ")));
    }

    #[test]
    fn a_configured_secret_matches_only_itself() {
        assert!(equals_configured("s3cret", Some("s3cret")));
        assert!(!equals_configured("s3cret ", Some("s3cret")));
        assert!(!equals_configured("s3cret", Some("s3cret ")));
    }

    #[test]
    fn a_bearer_token_is_read_from_its_scheme() {
        assert_eq!(bearer(Some("Bearer abc123")), Some("abc123"));
        // RFC 7235: the scheme name is case-insensitive, the token is not.
        assert_eq!(bearer(Some("bearer abc123")), Some("abc123"));
        assert_eq!(bearer(Some("BEARER abc123")), Some("abc123"));
        assert_eq!(bearer(Some("  Bearer abc123  ")), Some("abc123"));
    }

    #[test]
    fn a_malformed_authorization_header_yields_nothing() {
        assert_eq!(bearer(None), None);
        assert_eq!(bearer(Some("")), None);
        assert_eq!(bearer(Some("Bearer")), None);
        assert_eq!(bearer(Some("Bearer   ")), None);
        // A different scheme is not a bearer token.
        assert_eq!(bearer(Some("Basic dXNlcjpwYXNz")), None);
        // No scheme at all.
        assert_eq!(bearer(Some("abc123")), None);
    }

    #[test]
    fn a_token_may_contain_spaces_it_was_given() {
        // Only the first space separates scheme from token; the rest belongs to the credential
        // and must survive intact rather than being silently trimmed to a prefix.
        assert_eq!(bearer(Some("Bearer a b c")), Some("a b c"));
    }
}
