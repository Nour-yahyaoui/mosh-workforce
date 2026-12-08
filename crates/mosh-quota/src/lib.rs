//! mosh-quota — Usage metering, daily limits and plans.
//!
//! Every account gets a free daily grant of heavy work. The grant is not a token budget:
//! tokens are unknowable before a model answers, and a user who is cut off mid-file is
//! worse served than one who was told no up front. So the unit is the **request**, and the
//! limit counts requests, not money.
//!
//! Why a request and not a dollar amount: a router hides which model it picked, so cost is
//! only known after the fact. Counting requests keeps the arithmetic exact, the promise
//! clear ("three heavy tasks a day"), and the worst case bounded by `max_tokens` times the
//! grant.
//!
//! The counter is per account per calendar day in the operator's timezone, because "a day"
//! means the user's day. `check` runs before a request; `commit` runs after it succeeds.
//! Both are fallible by design: a metering store that is down must refuse heavy work rather
//! than let it run unmetered.

pub mod calendar;

use serde::{Deserialize, Serialize};

/// What a user is entitled to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    /// The free daily grant. No payment method, no commitment.
    Free,
    /// Subscription: a larger daily allowance. Billing is built but switched off, so this
    /// plan is only reachable once `BILLING_ENABLED` is on.
    Pro,
}

impl Plan {
    pub fn parse(value: Option<&str>) -> Plan {
        match value.map(str::trim) {
            Some("pro") => Plan::Pro,
            _ => Plan::Free,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Plan::Free => "free",
            Plan::Pro => "pro",
        }
    }
}

/// The limits themselves. Defaults are the shipped policy and can be overridden by the
/// operator without a code change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    /// Heavy requests per day on the free plan.
    pub free_daily_requests: u32,
    /// Heavy requests per day on the paid plan.
    pub pro_daily_requests: u32,
}

impl Default for Policy {
    fn default() -> Self {
        // Three is deliberate: enough to finish a real coding task (ask, revise, fix), few
        // enough that a shared $50 pot serves many people. One is too few to be useful, ten
        // is a pot per user.
        Self { free_daily_requests: 3, pro_daily_requests: 50 }
    }
}

impl Policy {
    /// Read overrides from the environment, keeping the defaults for anything unset or
    /// unparsable. A zero is treated as unset: a limit of zero would silently disable the
    /// feature instead of expressing an intent.
    pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Policy {
        let read = |name: &str| {
            get(name)
                .and_then(|value| value.trim().parse::<u32>().ok())
                .filter(|value| *value > 0)
        };
        let defaults = Policy::default();
        Policy {
            free_daily_requests: read("MOSH_FREE_DAILY_REQUESTS")
                .unwrap_or(defaults.free_daily_requests),
            pro_daily_requests: read("MOSH_PRO_DAILY_REQUESTS")
                .unwrap_or(defaults.pro_daily_requests),
        }
    }

    pub fn allowance(self, plan: Plan) -> u32 {
        match plan {
            Plan::Free => self.free_daily_requests,
            Plan::Pro => self.pro_daily_requests,
        }
    }
}

/// The outcome of asking for permission, written for a person to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// `remaining` heavy requests are left today, after this one is counted.
    Allowed { plan: Plan, remaining: u32, allowance: u32 },
    /// The grant is spent. `resets_at` is a UTC date, `YYYY-MM-DD`.
    Exhausted { plan: Plan, allowance: u32, resets_at: String },
}

impl Decision {
    pub fn allowed(&self) -> bool {
        matches!(self, Decision::Allowed { .. })
    }
}

/// Decide whether a request may run, given how many have already run today.
pub fn decide(policy: Policy, plan: Plan, used_today: u32, resets_at: &str) -> Decision {
    let allowance = policy.allowance(plan);
    if used_today >= allowance {
        return Decision::Exhausted {
            plan,
            allowance,
            resets_at: resets_at.to_owned(),
        };
    }
    Decision::Allowed { plan, remaining: allowance - used_today - 1, allowance }
}

/// Turn "requests used" into a percentage the UI can draw, clamped to 100.
pub fn percent_used(used: u32, allowance: u32) -> u8 {
    if allowance == 0 {
        return 100;
    }
    ((u64::from(used.min(allowance)) * 100) / u64::from(allowance)) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> Policy {
        Policy { free_daily_requests: 3, pro_daily_requests: 50 }
    }

    #[test]
    fn the_grant_counts_down_and_then_stops() {
        let policy = policy();
        assert_eq!(
            decide(policy, Plan::Free, 0, "2026-12-09"),
            Decision::Allowed { plan: Plan::Free, remaining: 2, allowance: 3 }
        );
        assert_eq!(
            decide(policy, Plan::Free, 2, "2026-12-09"),
            Decision::Allowed { plan: Plan::Free, remaining: 0, allowance: 3 }
        );
        assert_eq!(
            decide(policy, Plan::Free, 3, "2026-12-09"),
            Decision::Exhausted { plan: Plan::Free, allowance: 3, resets_at: "2026-12-09".into() }
        );
        // Over-counting must not wrap around.
        assert!(!decide(policy, Plan::Free, 9, "2026-12-09").allowed());
    }

    #[test]
    fn a_paid_plan_has_its_own_allowance() {
        let policy = policy();
        assert_eq!(
            decide(policy, Plan::Pro, 3, "2026-12-09"),
            Decision::Allowed { plan: Plan::Pro, remaining: 46, allowance: 50 }
        );
        assert!(!decide(policy, Plan::Pro, 50, "2026-12-09").allowed());
    }

    #[test]
    fn defaults_favour_a_shared_pot() {
        let policy = Policy::default();
        assert_eq!(policy.free_daily_requests, 3);
        assert!(policy.pro_daily_requests > policy.free_daily_requests);
    }

    #[test]
    fn overrides_are_read_but_never_zero_or_junk() {
        let policy = Policy::from_env(|name| match name {
            "MOSH_FREE_DAILY_REQUESTS" => Some("7".into()),
            "MOSH_PRO_DAILY_REQUESTS" => Some("0".into()),
            _ => None,
        });
        assert_eq!(policy.free_daily_requests, 7);
        assert_eq!(policy.pro_daily_requests, Policy::default().pro_daily_requests);
        let junk = Policy::from_env(|name| match name {
            "MOSH_FREE_DAILY_REQUESTS" => Some("lots".into()),
            _ => None,
        });
        assert_eq!(junk.free_daily_requests, Policy::default().free_daily_requests);
    }

    #[test]
    fn unknown_plans_are_free_not_paid() {
        assert_eq!(Plan::parse(Some("enterprise")), Plan::Free);
        assert_eq!(Plan::parse(Some("pro")), Plan::Pro);
        assert_eq!(Plan::parse(None), Plan::Free);
    }

    #[test]
    fn percentage_is_clamped_and_safe_at_zero() {
        assert_eq!(percent_used(0, 3), 0);
        assert_eq!(percent_used(1, 3), 33);
        assert_eq!(percent_used(3, 3), 100);
        assert_eq!(percent_used(99, 3), 100);
        assert_eq!(percent_used(0, 0), 100);
    }
}
