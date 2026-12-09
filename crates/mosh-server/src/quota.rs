//! Daily heavy-work metering.
//!
//! The rule that matters: **concurrent requests must not overspend**. Two requests
//! arriving together must not both see "1 of 3 used". So the counter is claimed with a
//! single conditional statement, and a row coming back is the only proof of a grant:
//!
//! ```sql
//! INSERT … VALUES (…, 1) ON CONFLICT … DO UPDATE SET used = used + 1
//!   WHERE used < $limit RETURNING used
//! ```
//!
//! `RETURNING` yields a row only when the `WHERE` held, which makes "increment and check"
//! one atomic step instead of a read followed by a write.
//!
//! Without a database the same rule is enforced in memory, which is correct for a single
//! process and is what local mode uses. Metering never silently allows a request: if the
//! store cannot answer, heavy work is refused with a plain reason rather than run
//! unmetered.

use actix_web::HttpResponse;
use std::collections::HashMap;
use std::sync::Mutex;

use mosh_quota::calendar;
use mosh_quota::{percent_used, Decision, Plan, Policy};
use serde_json::{json, Value};

use crate::db::Db;
use crate::lock::lock;

/// Requests per account per local day, plus who is on which plan.
///
/// `Clone` shares the same counters — `Arc` around the map and the pool — so a scoped
/// workspace enforces one global limit rather than one per account object.
#[derive(Clone)]
pub struct Meter {
    policy: Policy,
    /// `(owner, date) -> used`. Only used when no database is configured.
    memory: std::sync::Arc<Mutex<HashMap<(String, String), u32>>>,
    db: Db,
}

impl Meter {
    pub fn new(policy: Policy, db: Db) -> Self {
        Self { policy, memory: std::sync::Arc::new(Mutex::new(HashMap::new())), db }
    }

    pub fn policy(&self) -> Policy {
        self.policy
    }

    fn now() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs() as i64)
            .unwrap_or(0)
    }

    /// Ask for permission to run one heavy request, and consume it if granted.
    ///
    /// Consuming up front is deliberate: a request that fails mid-stream has still been
    /// sent to the provider and billed, so returning the grant would misrepresent the cost.
    pub async fn claim(&self, owner: &str, plan: Plan) -> Result<Decision, String> {
        let now = Self::now();
        let today = calendar::local_date(now);
        let resets_at = calendar::resets_at(now);
        let allowance = self.policy.allowance(plan);

        // A row comes back only when the conditional UPDATE held, so a `Some` here is the
        // proof of a grant, not merely a count.
        let granted: Option<u32> = match self.db.pool() {
            Some(pool) => {
                let row: Option<(i32,)> = sqlx::query_as(
                    "INSERT INTO usage_days (owner, day, used, plan)
                     VALUES ($1, $2, 1, $3)
                     ON CONFLICT (owner, day) DO UPDATE
                       SET used = usage_days.used + 1, plan = EXCLUDED.plan
                       WHERE usage_days.used < $4
                     RETURNING used",
                )
                .bind(owner)
                .bind(&today)
                .bind(plan.id())
                .bind(allowance as i32)
                .fetch_optional(&pool)
                .await
                .map_err(|error| {
                    log::error!("quota: claiming a request failed: {error}");
                    "Usage metering is unavailable, so heavy work is paused. Try again shortly."
                        .to_string()
                })?;
                row.map(|(used,)| used.max(0) as u32)
            }
            None => {
                let mut counts = lock(&self.memory, "quota counters");
                let entry = counts.entry((owner.to_owned(), today.clone())).or_insert(0);
                if *entry < allowance {
                    *entry += 1;
                    Some(*entry)
                } else {
                    None
                }
            }
        };

        Ok(match granted {
            // `used` includes this request, so what is left is `allowance - used`.
            Some(used) => Decision::Allowed {
                plan,
                remaining: allowance.saturating_sub(used),
                allowance,
            },
            None => Decision::Exhausted { plan, allowance, resets_at },
        })
    }

    /// What the UI and the chat header show. Never spends anything.
    pub async fn status(&self, owner: &str, plan: Plan) -> Value {
        let now = Self::now();
        let today = calendar::local_date(now);
        let allowance = self.policy.allowance(plan);
        let used = match self.db.pool() {
            Some(pool) => {
                let row: Option<(i32,)> =
                    sqlx::query_as("SELECT used FROM usage_days WHERE owner = $1 AND day = $2")
                        .bind(owner)
                        .bind(&today)
                        .fetch_optional(&pool)
                        .await
                        .ok()
                        .flatten();
                row.map(|(used,)| used.max(0) as u32).unwrap_or(0)
            }
            None => lock(&self.memory, "quota counters")
                .get(&(owner.to_owned(), today.clone()))
                .copied()
                .unwrap_or(0),
        };
        json!({
            "plan": plan.id(),
            "used": used.min(allowance),
            "allowance": allowance,
            "remaining": allowance.saturating_sub(used),
            "percent_used": percent_used(used, allowance),
            "resets_at": calendar::resets_at(now),
            "seconds_until_reset": calendar::seconds_until_reset(now),
            // Says which store answered, so a surprising number is explainable.
            "metering": if self.db.enabled() { "database" } else { "memory" },
        })
    }
}

/// The person the grant belongs to. Without sign-in, each visitor gets their own grant so
/// one anonymous user cannot drain everyone else's share.
/// The plan currently in force, from the environment rather than from the request.
///
/// `Pro` is unreachable while `BILLING_ENABLED` is off, which is the shipped default: the free
/// grant is the whole product until a payment has actually been recorded somewhere. A request
/// header never decides this — a plan is a property of an account, and the desk has no
/// legitimate way to upgrade itself.
pub fn current_plan() -> Plan {
    let billing_on = std::env::var("BILLING_ENABLED").as_deref() == Ok("true");
    Plan::parse(billing_on.then_some("pro"))
}

pub fn owner_for(account: Option<&str>, fingerprint: &str) -> String {
    match account.filter(|account| !account.trim().is_empty()) {
        Some(account) => format!("account:{account}"),
        None => format!("visitor:{fingerprint}"),
    }
}

/// A refused heavy request: 429 with the reset time, so the client can say "tomorrow",
/// or "in four hours", instead of showing a generic failure.
pub fn refusal(decision: mosh_quota::Decision, status: serde_json::Value) -> HttpResponse {
    let resets_at = match &decision {
        mosh_quota::Decision::Exhausted { resets_at, .. } => resets_at.clone(),
        _ => String::new(),
    };
    let seconds = status
        .get("seconds_until_reset")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or(0);
    let hours = (seconds + 3599) / 3600;
    HttpResponse::TooManyRequests()
        .insert_header(("Cache-Control", "no-store"))
        .insert_header(("Retry-After", seconds.to_string()))
        .json(json!({
            "error": format!(
                "Your free heavy-work grant for today is used. It resets in about {hours} hour(s), at midnight ({resets_at})."
            ),
            "code": "daily_grant_exhausted",
            "quota": status,
            "resets_at": resets_at,
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn meter() -> Meter {
        Meter::new(Policy::default(), Db::init(None).await)
    }

    #[tokio::test]
    async fn the_free_grant_is_three_requests_then_refused() {
        let meter = meter().await;
        for expected in [2, 1, 0] {
            match meter.claim("visitor:a", Plan::Free).await {
                Ok(Decision::Allowed { remaining, .. }) => assert_eq!(remaining, expected),
                other => panic!("expected an allowed request, got {other:?}"),
            }
        }
        match meter.claim("visitor:a", Plan::Free).await {
            Ok(Decision::Exhausted { allowance, resets_at, .. }) => {
                assert_eq!(allowance, 3);
                assert!(!resets_at.is_empty());
            }
            other => panic!("the fourth request should be refused, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_refused_request_does_not_advance_the_counter() {
        let meter = meter().await;
        for _ in 0..3 {
            let _ = meter.claim("visitor:x", Plan::Free).await;
        }
        let _ = meter.claim("visitor:x", Plan::Free).await;
        let status = meter.status("visitor:x", Plan::Free).await;
        assert_eq!(status["used"], 3, "refusals must not be counted as usage");
    }

    #[tokio::test]
    async fn grants_are_per_owner_not_global() {
        let meter = meter().await;
        assert!(meter.claim("visitor:a", Plan::Free).await.expect("claim").allowed());
        assert!(meter.claim("visitor:b", Plan::Free).await.expect("claim").allowed());
        let status = meter.status("visitor:b", Plan::Free).await;
        assert_eq!(status["used"], 1, "one visitor must not spend another's grant");
    }

    #[tokio::test]
    async fn status_never_consumes_a_grant() {
        let meter = meter().await;
        let before = meter.status("visitor:c", Plan::Free).await;
        let after = meter.status("visitor:c", Plan::Free).await;
        assert_eq!(before["remaining"], after["remaining"]);
        assert_eq!(after["allowance"], 3);
        assert_eq!(after["percent_used"], 0);
        assert_eq!(after["metering"], "memory");
    }

    #[tokio::test]
    async fn a_paid_plan_gets_its_own_allowance() {
        let meter = meter().await;
        match meter.claim("account:nour", Plan::Pro).await {
            Ok(Decision::Allowed { remaining, allowance, .. }) => {
                assert_eq!(allowance, 50);
                assert_eq!(remaining, 49);
            }
            other => panic!("expected the pro allowance, got {other:?}"),
        }
    }

    #[test]
    fn owners_are_separated_by_kind() {
        assert_eq!(owner_for(Some("nour"), "abc"), "account:nour");
        assert_eq!(owner_for(None, "abc"), "visitor:abc");
        assert_eq!(owner_for(Some("  "), "abc"), "visitor:abc");
    }
}
