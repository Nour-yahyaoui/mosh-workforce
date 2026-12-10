//! How warm the model is allowed to be.
//!
//! One number decides whether a reply reads like a person or a manual, and it is not the same
//! number for both jobs: a conversation at 0.2 is flat, and code at 0.7 invents a function name
//! the second time it refers to it. The defaults live per role; the environment can override
//! them for an operator debugging a specific deployment, and nothing else may.
//!
//! Kept out of `provider.rs` (a 400-line ceiling) and out of `brain.rs` (the transport): this is
//! policy, and policy is easier to test alone than through an HTTP client.

/// Ceiling for a sampling temperature. Providers accept 2.0, but past 1.5 a chat model starts
/// writing two answers and picking one, which is never what a person wanted.
pub const MAX_TEMPERATURE: f32 = 1.5;

/// One sampling temperature, from an env override or the role's default.
///
/// An override outside `0.0..=MAX_TEMPERATURE`, or one that is not a number, is ignored with a
/// warning rather than clamped: a typo in a hosting dashboard should leave the default running,
/// and silently turning `2.0` into `1.5` would hide the mistake for as long as nobody read logs.
pub fn temperature_from_env(var: &str, default: f32) -> f32 {
    match std::env::var(var) {
        Ok(raw) => match parse_temperature(&raw) {
            Some(value) => value,
            None => {
                log::warn!(
                    "{var}={raw:?} is not a temperature in 0.0..={MAX_TEMPERATURE}; \
                     using {default}"
                );
                default
            }
        },
        Err(_) => default,
    }
}

/// `Some` only for a finite number inside the accepted range. A model API rejects the rest, and
/// a rejected request is a whole turn lost — so the range is checked here, once.
pub fn parse_temperature(raw: &str) -> Option<f32> {
    let value: f32 = raw.trim().parse().ok()?;
    (value.is_finite() && (0.0..=MAX_TEMPERATURE).contains(&value)).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_temperature_is_taken_only_inside_the_range() {
        assert_eq!(parse_temperature("0"), Some(0.0));
        assert_eq!(parse_temperature(" 0.35 "), Some(0.35));
        assert_eq!(parse_temperature("1.5"), Some(MAX_TEMPERATURE));
        for bad in ["1.6", "-0.1", "2.0", "warm", "", "NaN", "inf"] {
            assert_eq!(parse_temperature(bad), None, "{bad:?} must be refused");
        }
    }

    /// A typo in a hosting dashboard must leave the default running, not crash the server and
    /// not be silently bent into range.
    #[test]
    fn a_bad_override_falls_back_to_the_default() {
        let key = "MOSH_TEMP_TEST_BAD";
        std::env::set_var(key, "hot");
        assert_eq!(temperature_from_env(key, 0.4), 0.4);
        std::env::set_var(key, "9");
        assert_eq!(temperature_from_env(key, 0.4), 0.4);
        std::env::set_var(key, "0.9");
        assert_eq!(temperature_from_env(key, 0.4), 0.9);
        std::env::remove_var(key);
        assert_eq!(temperature_from_env(key, 0.4), 0.4);
    }
}
