//! What must never be written down.
//!
//! A memory store is a place where text accumulates forever, which makes it the worst possible
//! place for a password someone pasted while asking for help. The rule here is narrow on purpose:
//! refuse the shape of things that are recognisably secret, and let everything else through. A
//! detector that is too broad quietly stops remembering anything useful, which is its own failure.
//!
//! The patterns are about *shape*, never about a person: an assignment whose value looks like a
//! key, a bearer token, a private-key header, a card number that passes its own checksum, a
//! long random-looking run of characters. Text that merely mentions "password" is not a secret and
//! is allowed — a note explaining *how* to rotate one is exactly the kind of thing worth keeping.

/// A reason a note was refused, or `None` when it is safe to store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sensitive {
    /// `password = ...`, `API_KEY: ...`, `secret="..."`.
    Assignment,
    /// `Bearer ...`, `sk-...`, `ghp_...`.
    Token,
    /// A PEM private-key header.
    PrivateKey,
    /// Sixteen digits that pass the Luhn check.
    CardNumber,
}

impl Sensitive {
    pub fn describe(self) -> &'static str {
        match self {
            Sensitive::Assignment => "a credential assignment",
            Sensitive::Token => "an access token",
            Sensitive::PrivateKey => "a private key",
            Sensitive::CardNumber => "a card number",
        }
    }
}

/// The word stems that mark a value worth inspecting. Matched case-insensitively.
const SECRET_WORDS: &[&str] = &[
    "password", "passwd", "secret", "token", "api_key", "apikey", "api-key", "access_key",
    "private_key", "client_secret",
];

/// Refuse text that contains a recognisably secret value.
pub fn inspect(text: &str) -> Option<Sensitive> {
    let lowered = text.to_lowercase();
    if lowered.contains("-----begin") && lowered.contains("private key") {
        return Some(Sensitive::PrivateKey);
    }
    for word in SECRET_WORDS {
        if assigns_a_value(&lowered, word) {
            return Some(Sensitive::Assignment);
        }
    }
    if contains_token(text) {
        return Some(Sensitive::Token);
    }
    if contains_card_number(text) {
        return Some(Sensitive::CardNumber);
    }
    None
}

/// `word` followed closely by `=` or `:` and a value that is not obviously a placeholder. A note
/// saying "set the password via the environment" is not a secret; `password=hunter2` is.
fn assigns_a_value(lowered: &str, word: &str) -> bool {
    let mut rest = lowered;
    while let Some(at) = rest.find(word) {
        let after = &rest[at + word.len()..];
        let trimmed = after.trim_start();
        if let Some(value) = trimmed.strip_prefix('=').or_else(|| trimmed.strip_prefix(':')) {
            if looks_like_a_secret_value(value) {
                return true;
            }
        }
        rest = after;
    }
    false
}

/// A value counts as secret when it has some length and is not a placeholder people write in docs.
fn looks_like_a_secret_value(value: &str) -> bool {
    let value = value.trim_start();
    let word: String = value
        .chars()
        .take_while(|character| !character.is_whitespace() && *character != ',')
        .collect();
    let trimmed = word.trim_matches(|c| c == '"' || c == '\'' || c == '`');
    if trimmed.len() < 6 {
        return false;
    }
    const PLACEHOLDERS: &[&str] =
        &["...", "xxx", "***", "<", "changeme", "your", "example", "redacted", "null", "none"];
    !PLACEHOLDERS.iter().any(|placeholder| trimmed.contains(placeholder))
}

fn contains_token(text: &str) -> bool {
    // Checked before the split, because splitting on whitespace would separate "Bearer" from the
    // token that makes it a credential.
    if let Some(at) = text.find("Bearer ") {
        if text[at + "Bearer ".len()..].trim_start().len() >= 12 {
            return true;
        }
    }
    for token in text.split(|c: char| c.is_whitespace() || c == '"' || c == '\'') {
        if token.starts_with("sk-") || token.starts_with("ghp_") || token.starts_with("gho_") {
            return true;
        }
        // A long unbroken run of letters and digits with both is a key far more often than it is
        // prose; prose has punctuation between its words.
        if token.len() >= 32
            && token.chars().all(|c| c.is_ascii_alphanumeric())
            && token.chars().any(|c| c.is_ascii_digit())
            && token.chars().any(|c| c.is_ascii_alphabetic())
        {
            return true;
        }
    }
    false
}

/// A card number: 13–19 digits, possibly grouped with spaces or dashes, that passes Luhn. The
/// checksum is what keeps this from refusing every long number in a note.
///
/// Grouping is why this scans runs rather than splitting on whitespace: `4242 4242 4242 4242` is
/// one number in four pieces, and treating each piece alone would never see a card.
fn contains_card_number(text: &str) -> bool {
    let mut run = String::new();
    for character in text.chars().chain(std::iter::once('\n')) {
        if character.is_ascii_digit() || character == ' ' || character == '-' {
            run.push(character);
            continue;
        }
        if has_card_number(&run) {
            return true;
        }
        run.clear();
    }
    false
}

fn has_card_number(run: &str) -> bool {
    let plain: String = run.chars().filter(char::is_ascii_digit).collect();
    (13..=19).contains(&plain.len()) && luhn(&plain)
}

fn luhn(number: &str) -> bool {
    let mut sum = 0u32;
    let mut double = false;
    for character in number.chars().rev() {
        let Some(digit) = character.to_digit(10) else {
            return false;
        };
        let digit = if double {
            let doubled = digit * 2;
            if doubled > 9 {
                doubled - 9
            } else {
                doubled
            }
        } else {
            digit
        };
        sum += digit;
        double = !double;
    }
    sum % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_real_looking_credential_is_refused() {
        assert_eq!(inspect("password=hunter2"), Some(Sensitive::Assignment));
        let key = "API_KEY: a8f5f167f44f4964e6c998dee827110c";
        assert_eq!(inspect(key), Some(Sensitive::Assignment));
        assert_eq!(inspect("use sk-abc123def456ghi789 now"), Some(Sensitive::Token));
        assert_eq!(inspect("Authorization: Bearer abcdefghijklmnop"), Some(Sensitive::Token));
    }

    #[test]
    fn a_private_key_header_is_refused() {
        let note = "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END";
        assert_eq!(inspect(note), Some(Sensitive::PrivateKey));
    }

    #[test]
    fn a_card_number_that_passes_its_checksum_is_refused_and_one_that_fails_is_not() {
        // 4242 4242 4242 4242 is the standard Luhn-valid test number.
        assert_eq!(inspect("card 4242 4242 4242 4242"), Some(Sensitive::CardNumber));
        assert_eq!(inspect("card 4242 4242 4242 4243"), None);
        assert_eq!(inspect("build 20260101 took 40 seconds"), None);
    }

    /// A note about the *topic* of secrets is not a secret. This is the case a broad detector
    /// would wrongly refuse, and it is the one that matters: it is the kind of note worth keeping.
    #[test]
    fn talking_about_passwords_is_not_storing_one() {
        assert_eq!(inspect("rotate the database password at the end of each quarter"), None);
        assert_eq!(inspect("the password is set from the environment"), None);
        assert_eq!(inspect("api_key = <your key>"), None);
        assert_eq!(inspect("token: changeme"), None);
    }

    #[test]
    fn luhn_agrees_with_the_textbook_cases() {
        assert!(luhn("4242424242424242"));
        assert!(luhn("79927398713"));
        assert!(!luhn("79927398710"));
    }

    #[test]
    fn every_reason_says_what_it_found() {
        for reason in [
            Sensitive::Assignment,
            Sensitive::Token,
            Sensitive::PrivateKey,
            Sensitive::CardNumber,
        ] {
            assert!(!reason.describe().is_empty());
        }
    }
}
