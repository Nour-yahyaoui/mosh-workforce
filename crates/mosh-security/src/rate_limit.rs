//! A sliding window over caller keys, sized so a bug cannot grow without a bound.
//!
//! Two things this is not:
//!
//! - **It is not the account's daily grant.** The grant (`mosh-quota`) bounds how much money
//!   one account spends per day. This bounds how fast anyone — including someone with no
//!   account at all — can ask for expensive work. Both are applied to `/api/chat`, in
//!   different places, because they fail for different reasons and report different things.
//! - **It is not a token bucket.** A window is coarser, but it is the shape an operator can
//!   reason about: "20 heavy requests per minute per client" is a sentence; a refill rate is
//!   arithmetic in a support conversation.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// The stable machine-readable code a refusal carries, distinct from the quota's
/// `daily_grant_exhausted` so a client can tell "slow down" from "come back tomorrow".
pub const REFUSAL_CODE: &str = "rate_limited";

/// How many requests, over what window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit {
    pub requests: u32,
    pub window: Duration,
}

impl Limit {
    pub const fn new(requests: u32, window: Duration) -> Self {
        Self { requests, window }
    }

    /// `MOSH_CHAT_RATE_LIMIT` as `requests/window-seconds`, defaulting to 12 per minute.
    ///
    /// `off` (any case) and `0/…` disable the limiter. Disabling it is an explicit, visible
    /// act in the environment; a missing variable never disables it.
    pub fn parse(raw: Option<&str>) -> Result<Option<Self>, String> {
        let Some(raw) = raw.map(str::trim).filter(|raw| !raw.is_empty()) else {
            return Ok(Some(Self::new(12, Duration::from_secs(60))));
        };
        if raw.eq_ignore_ascii_case("off") {
            return Ok(None);
        }
        let (requests, seconds) = raw
            .split_once('/')
            .ok_or_else(|| format!("{raw}: expected requests/window-seconds, e.g. 12/60"))?;
        let requests: u32 = requests
            .trim()
            .parse()
            .map_err(|_| format!("{raw}: {requests} is not a request count"))?;
        let seconds: u64 = seconds
            .trim()
            .parse()
            .map_err(|_| format!("{raw}: {seconds} is not a window in seconds"))?;
        if requests == 0 || seconds == 0 {
            return Ok(None);
        }
        Ok(Some(Self::new(requests, Duration::from_secs(seconds))))
    }
}

/// Why a request was refused, in terms the client can be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    /// Seconds until the window frees a slot. At least one.
    pub retry_after: u64,
    /// The window's worth of requests, for the `X-RateLimit-Limit` header.
    pub limit: u32,
}

/// Per-key sliding windows.
///
/// The state is bounded on purpose: at most [`RateLimit::MAX_KEYS`] callers are tracked, and
/// when a new key arrives at the cap the least recently seen entry is evicted. An unbounded
/// `HashMap` keyed on a request header is a memory exhaustion bug waiting for a scanner.
pub struct RateLimit {
    limit: Option<Limit>,
    seen: HashMap<String, Vec<Instant>>,
}

impl RateLimit {
    /// Enough for every real client of one process and small enough to stay a rounding error
    /// in memory: 16 000 keys × a window of instants.
    pub const MAX_KEYS: usize = 16_000;

    /// `None` means the limiter is off.
    pub fn new(limit: Option<Limit>) -> Self {
        Self { limit, seen: HashMap::new() }
    }

    /// Read `MOSH_CHAT_RATE_LIMIT`. Absent keeps the default; `off` disables.
    pub fn from_env(read: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        Ok(Self::new(Limit::parse(read("MOSH_CHAT_RATE_LIMIT").as_deref())?))
    }

    pub fn limit(&self) -> Option<Limit> {
        self.limit
    }

    /// Put one request against `key` at `now`. `Ok` is a grant; `Err` carries the refusal.
    ///
    /// A key with no history, or whose whole history has aged out, is granted. Nothing is
    /// recorded on a refusal: a refused caller must not make the next window's queue longer
    /// by hammering.
    pub fn check(&mut self, key: &str, now: Instant) -> Result<(), Refused> {
        let Some(limit) = self.limit else {
            return Ok(());
        };
        let window = limit.window;
        let entries = self.entry(key);
        entries.retain(|at| now.duration_since(*at) < window);
        if entries.len() >= limit.requests as usize {
            let oldest = entries.first().copied().unwrap_or(now);
            let waited = now.duration_since(oldest);
            let remaining = window.saturating_sub(waited);
            // `Retry-After` is in whole seconds and zero would tell a client to retry
            // immediately, so round up to one.
            let retry_after = remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0);
            return Err(Refused { retry_after: retry_after.max(1), limit: limit.requests });
        }
        entries.push(now);
        Ok(())
    }

    /// The window for `key`, creating a slot if needed. At the cap, the least recently seen
    /// caller makes room — a bounded table is the point.
    fn entry(&mut self, key: &str) -> &mut Vec<Instant> {
        if !self.seen.contains_key(key) && self.seen.len() >= Self::MAX_KEYS {
            let oldest = self
                .seen
                .iter()
                .min_by_key(|(_, times)| times.last().copied())
                .map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                self.seen.remove(&oldest);
            }
        }
        self.seen.entry(key.to_string()).or_insert_with(|| Vec::with_capacity(8))
    }

    /// Forget a caller once it stops asking, so a scan of one-shot keys does not leave a
    /// full table behind. Called on the same timer as any other housekeeping.
    pub fn sweep(&mut self, now: Instant) {
        let Some(limit) = self.limit else {
            return;
        };
        let window = limit.window;
        self.seen.retain(|_, times| {
            times.retain(|at| now.duration_since(*at) < window);
            !times.is_empty()
        });
    }

    pub fn tracked(&self) -> usize {
        self.seen.len()
    }
}
