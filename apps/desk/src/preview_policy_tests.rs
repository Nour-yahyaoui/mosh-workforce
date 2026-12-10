//! What a preview response promises, tested apart from how it is served.
//!
//! `preview.rs` is at the 400-line ceiling, and these are the assertions that make it safe to run
//! model-written code in a preview — too important to sit at the bottom of a file that is already
//! having to economise.

use crate::preview::{CDN_ALLOWLIST, PREVIEW_CSP};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policy_forbids_framing_from_anywhere_but_the_desk() {
        // The page is model-written code. It may run, and it may not be framed by a stranger.
        // The header is the guarantee; the iframe's `sandbox` is a second line, and removing
        // either one still looks like working previews in a same-origin test.
        assert!(PREVIEW_CSP.contains("frame-ancestors 'self'"));
        assert!(!PREVIEW_CSP.contains("frame-ancestors *"));
        assert!(PREVIEW_CSP.contains("object-src 'none'"));
        assert!(PREVIEW_CSP.contains("base-uri 'none'"));
    }

    /// The allow-list is only honest if it names the same hosts the prompt tells the model it may
    /// use. A page that imports Chart.js from a host the policy refuses renders empty, and the
    /// person reads that as "the model wrote broken code".
    #[test]
    fn the_policy_names_the_libraries_the_prompt_offers() {
        let prompt = include_str!("../../../crates/mosh-server/src/roster_prompts.rs");
        for host in CDN_ALLOWLIST {
            assert!(PREVIEW_CSP.contains(host), "{host} is offered but not allowed");
            // The prompt spells out the bare host, so the two lists are comparable by eye as
            // well as by this test.
            let bare = host.trim_start_matches("https://");
            assert!(prompt.contains(bare), "{host} is allowed but no prompt offers it");
        }
        assert!(PREVIEW_CSP.contains("connect-src 'none'"), "a preview cannot call out");
        assert!(!PREVIEW_CSP.contains("https: http:"), "the scheme wildcard must stay gone");
    }
}
