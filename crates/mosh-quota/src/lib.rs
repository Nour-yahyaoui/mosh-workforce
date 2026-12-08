//! mosh-quota — Usage metering, daily limits and plans.
//!
//! Owns `units = f(tokens, tier, tools)`, `check(account, estimate)` before a call and
//! `commit(actual)` after it, the atomic daily counter that resets at 00:00 Africa/Tunis, and
//! the friendly four-language "limit reached" outcome.
//!
//! Concurrent requests must not overspend; the counter update is a single conditional
//! statement, not read-then-write.
