//! How long to wait when a provider says "not yet".
//!
//! Split out of [`crate::brain`] because the arithmetic here is the part with edge cases — a
//! compound `1h2m3.5s`, an HTTP date, a per-day budget with no reset header — and the caller only
//! needs one number back. Keeping it beside the request loop meant the loop's own file grew past
//! the repository's size limit every time a retry cost another line.
//!
//! Every path clamps to between one second and seven days. A provider that reports a negative or
//! absurd delay must not turn into a busy loop or a month-long quiet key: the lower bound turns
//! "retry immediately" into a real wait, and the upper bound keeps a nonsense header from
//! silencing a key forever.

use std::time::{Duration, SystemTime};

use serde_json::Value;

/// Prefer the provider's Retry-After (seconds or HTTP date), then the reset for
/// the exhausted budget. A TPD/RPD fallback waits a day, not a tight retry loop.
pub fn rate_limit_delay(headers: &reqwest::header::HeaderMap, error: &Value) -> Duration {
    let header = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    if let Some(value) = header("retry-after") {
        if let Some(delay) = parse_delay(value) {
            return delay;
        }
        if let Ok(date) = httpdate::parse_http_date(value) {
            return bounded_delay(
                date.duration_since(SystemTime::now()).unwrap_or_default().as_secs_f64(),
            );
        }
    }
    let message = error
        .pointer("/error/message")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut resets = Vec::new();
    for budget in ["tokens", "requests"] {
        let exhausted = header(&format!("x-ratelimit-remaining-{budget}"))
            .and_then(|value| value.parse::<f64>().ok())
            .is_some_and(|value| value <= 0.0);
        if exhausted {
            if let Some(delay) =
                header(&format!("x-ratelimit-reset-{budget}")).and_then(parse_delay)
            {
                resets.push(delay);
            }
        }
    }
    if let Some(delay) = resets.into_iter().max() {
        return delay;
    }
    if let Some(rest) = message.split("try again in ").nth(1) {
        if let Some(value) = rest.split_whitespace().next() {
            if let Some(delay) = parse_delay(value.trim_end_matches('.')) {
                return delay;
            }
        }
    }
    if message.contains("per day") || message.contains("tpd") || message.contains("rpd") {
        Duration::from_secs(86400)
    } else {
        Duration::from_secs(60)
    }
}

fn bounded_delay(seconds: f64) -> Duration {
    Duration::from_secs_f64(seconds.clamp(1.0, 7.0 * 86400.0).ceil())
}

/// Groq reset values can be compound durations, e.g. 1h2m3.5s or 250ms.
fn parse_delay(value: &str) -> Option<Duration> {
    if let Ok(seconds) = value.parse::<f64>() {
        return seconds.is_finite().then(|| bounded_delay(seconds));
    }
    let mut rest = value.trim();
    if rest.is_empty() {
        return None;
    }
    let mut total = 0.0;
    while !rest.is_empty() {
        let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.')?;
        let amount: f64 = rest[..end].parse().ok()?;
        rest = &rest[end..];
        let (unit, scale) = if rest.starts_with("ms") {
            (2, 0.001)
        } else if rest.starts_with('s') {
            (1, 1.0)
        } else if rest.starts_with('m') {
            (1, 60.0)
        } else if rest.starts_with('h') {
            (1, 3600.0)
        } else if rest.starts_with('d') {
            (1, 86400.0)
        } else {
            return None;
        };
        total += amount * scale;
        rest = &rest[unit..];
    }
    total.is_finite().then(|| bounded_delay(total))
}

#[cfg(test)]
mod tests {
    use super::*;
    // `HeaderName`/`HeaderValue` are imported for the tests only: the fn above takes a map.
    use reqwest::header::{HeaderName, HeaderValue};
    use serde_json::json;

    #[test]
    fn compound_and_sub_second_delays_are_read() {
        assert_eq!(parse_delay("1h2m3.5s").unwrap().as_secs(), 3724);
        assert_eq!(parse_delay("250ms").unwrap().as_secs(), 1);
        assert_eq!(parse_delay("3.2").unwrap().as_secs(), 4);
        for invalid in ["", "  ", "soon", "5x"] {
            assert!(parse_delay(invalid).is_none(), "{invalid}");
        }
    }

    #[test]
    fn a_per_day_budget_waits_a_day_and_a_plain_limit_waits_a_minute() {
        let headers = reqwest::header::HeaderMap::new();
        assert_eq!(
            rate_limit_delay(&headers, &json!({"error": {"message": "tokens per day exceeded"}}))
                .as_secs(),
            86400
        );
        assert_eq!(rate_limit_delay(&headers, &Value::Null).as_secs(), 60);
    }

    #[test]
    fn the_reset_header_beats_the_message_and_the_message_beats_the_default() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            HeaderName::from_static("x-ratelimit-remaining-tokens"),
            HeaderValue::from_static("0"),
        );
        headers.insert(
            HeaderName::from_static("x-ratelimit-reset-tokens"),
            HeaderValue::from_static("2m"),
        );
        assert_eq!(rate_limit_delay(&headers, &Value::Null).as_secs(), 120);

        let empty = reqwest::header::HeaderMap::new();
        let message = json!({"error": {"message": "Please try again in 7m2.5s. Visit settings."}});
        assert_eq!(rate_limit_delay(&empty, &message).as_secs(), 423);
    }

    #[test]
    fn a_retry_after_date_is_a_delay_not_an_instant() {
        let mut headers = reqwest::header::HeaderMap::new();
        let when = httpdate::fmt_http_date(SystemTime::now() + Duration::from_secs(30));
        headers.insert(
            reqwest::header::RETRY_AFTER,
            HeaderValue::from_str(&when).expect("httpdate output is a header value"),
        );
        let delay = rate_limit_delay(&headers, &Value::Null).as_secs();
        assert!((25..=31).contains(&delay), "{delay}");
    }

    #[test]
    fn a_garbage_reset_cannot_wait_forever() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            HeaderName::from_static("x-ratelimit-remaining-requests"),
            HeaderValue::from_static("0"),
        );
        headers.insert(
            HeaderName::from_static("x-ratelimit-reset-requests"),
            HeaderValue::from_static("99d"),
        );
        assert_eq!(rate_limit_delay(&headers, &Value::Null), Duration::from_secs(7 * 86400));
    }
}
