//! The WhatsApp webhook handshake, as a decision with no state.
//!
//! Meta verifies a webhook by calling `GET /webhook/whatsapp?hub.mode=subscribe` with a token
//! the operator chose, and expects the challenge back only if it matches. This module answers
//! that one question.
//!
//! It is separate from [`crate::agent`] because the answer has nothing to do with the support
//! agent, and because the agent has outgrown its line budget — the ratchet wants the decision
//! somewhere it can be read on its own.
//!
//! The comparison is constant-time. `==` on two `&str`s compares a length and then delegates to
//! `memcmp`, which stops at the first differing byte: a caller who can measure the reply learns
//! how many leading bytes they got right, and can recover the token one byte at a time with at
//! most 256 guesses per byte. The webhook is unauthenticated by nature, which is what makes it
//! worth walking.

use mosh_security::secret::equals_configured;

/// The challenge, if this handshake is the one we configured — otherwise nothing.
///
/// `configured` is the operator's `WHATSAPP_VERIFY_TOKEN`. An unset or blank token never
/// matches, so a deployment that forgot to configure one cannot be completed by sending a blank
/// `hub.verify_token`.
pub fn subscribe(mode: &str, provided: &str, configured: &str, challenge: &str) -> Option<String> {
    if mode != "subscribe" {
        return None;
    }
    if !equals_configured(provided, Some(configured)) {
        return None;
    }
    Some(challenge.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_handshake_answers_only_to_its_configured_token() {
        assert_eq!(subscribe("subscribe", "verify-me", "verify-me", "99887766"), Some("99887766".into()));
    }

    #[test]
    fn a_near_miss_token_is_refused() {
        // A prefix, a suffix, a case change, a stray space, a dropped byte. Under the old `==`
        // the first of these also *timed* differently from the rest, which is the leak.
        for wrong in ["verify-m", "verify-mee", "Verify-me", "verify-me ", "erify-me"] {
            assert_eq!(subscribe("subscribe", wrong, "verify-me", "c"), None, "{wrong:?}");
        }
    }

    #[test]
    fn the_token_is_compared_byte_for_byte_not_as_a_prefix() {
        assert_eq!(subscribe("subscribe", "", "verify-me", "c"), None);
        assert_eq!(subscribe("subscribe", "verify-me-and-more", "verify-me", "c"), None);
    }

    #[test]
    fn a_blank_configured_token_never_completes_the_handshake() {
        // The dangerous shape: both sides blank. `equals` alone would say yes.
        assert_eq!(subscribe("subscribe", "", "", "c"), None);
        assert_eq!(subscribe("subscribe", "   ", "   ", "c"), None);
    }

    #[test]
    fn a_mode_other_than_subscribe_is_refused_even_with_the_right_token() {
        assert_eq!(subscribe("unsubscribe", "verify-me", "verify-me", "c"), None);
        assert_eq!(subscribe("", "verify-me", "verify-me", "c"), None);
        assert_eq!(subscribe("SUBSCRIBE", "verify-me", "verify-me", "c"), None);
    }

    #[test]
    fn the_challenge_is_returned_verbatim() {
        // It is echoed into a text/plain body; it must not be reshaped on the way out.
        assert_eq!(subscribe("subscribe", "t", "t", "1158201444"), Some("1158201444".into()));
        assert_eq!(subscribe("subscribe", "t", "t", ""), Some(String::new()));
    }
}
