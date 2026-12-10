//! Sticky-key, model-first provider routing. Quota cooldowns are per (key, model),
//! shared by streaming chat and non-streaming agents. No lock is held over I/O.
//!
//! The pool is provider-agnostic: Groq and Arena both speak the OpenAI chat format, so
//! they differ only in prefix, base URL and error codes. Premium tiers pin a single model
//! (`pinned_model`) because rotating there would multiply cost onto the wrong account.
use std::collections::HashSet;
use crate::lock::lock;
use std::sync::Mutex;

use std::time::{Duration, Instant};

use serde_json::{json, Value};

/// Chat models, best first.
///
/// `openai/gpt-oss-safeguard-20b` used to sit at the end of this list. It is a safety
/// *classifier*: asked to hold a conversation it answers with a policy judgement, so a failover
/// that landed there did not produce a worse answer, it produced a different kind of object.
/// A chain that silently changes what it is doing is worse than a chain that stops.
pub const DEFAULT_MODELS: &[&str] = &[
    "openai/gpt-oss-120b",
    "openai/gpt-oss-20b",
    "qwen/qwen3.8-27b",
];

/// GROQ_MODELS is an explicit ordered list. Otherwise GROQ_MODEL remains the
/// preferred model, followed by the default fallbacks without duplicates.
pub fn configured_models(explicit: Option<&str>, preferred: Option<&str>) -> Vec<String> {
    let mut get = |name: &str| match name {
        "GROQ_MODELS" => explicit.map(str::to_owned),
        "GROQ_MODEL" => preferred.map(str::to_owned),
        _ => None,
    };
    configured_models_for("GROQ", DEFAULT_MODELS, &mut get)
}

pub fn configured_keys(mut get: impl FnMut(&str) -> Option<String>) -> Vec<String> {
    configured_keys_for("GROQ", &mut get)
}

/// Keys for any provider: `{prefix}_API_KEY`, then `{prefix}_API_KEY_1..6`, trimmed and
/// de-duplicated.
///
/// The bare form is accepted first because it is what people actually type — a single
/// `ARENA_API_KEY` in a hosting dashboard — and refusing it on a technicality would look
/// like the key was rejected.
pub fn configured_keys_for(prefix: &str, get: &mut impl FnMut(&str) -> Option<String>) -> Vec<String> {
    let mut keys = Vec::new();
    if let Some(key) = get(&format!("{prefix}_API_KEY")) {
        let key = key.trim();
        if !key.is_empty() {
            keys.push(key.to_owned());
        }
    }
    for slot in 1..=6 {
        if let Some(key) = get(&format!("{prefix}_API_KEY_{slot}")) {
            let key = key.trim();
            if !key.is_empty() && !keys.iter().any(|existing| existing == key) {
                keys.push(key.to_owned());
            }
        }
    }
    keys
}

/// `{prefix}_MODELS` (explicit ordered list), else `{prefix}_MODEL` then the defaults.
pub fn configured_models_for(
    prefix: &str,
    fallback: &[&str],
    get: &mut impl FnMut(&str) -> Option<String>,
) -> Vec<String> {
    let explicit = get(&format!("{prefix}_MODELS"));
    let preferred = get(&format!("{prefix}_MODEL"));
    let mut models = Vec::new();
    if let Some(list) = explicit.as_deref().filter(|list| !list.trim().is_empty()) {
        models.extend(
            list.split(',')
                .map(str::trim)
                .filter(|model| !model.is_empty())
                .map(str::to_owned),
        );
    } else {
        if let Some(first) = preferred.as_deref().filter(|model| !model.trim().is_empty()) {
            models.push(first.trim().to_owned());
        }
        models.extend(fallback.iter().map(|model| (*model).to_owned()));
    }
    let mut seen = HashSet::new();
    models.retain(|model| seen.insert(model.clone()));
    if models.is_empty() {
        models.extend(fallback.iter().map(|model| (*model).to_owned()));
    }
    models
}

struct Routing {
    active_key: usize,
    last_model: Option<usize>,
    cooldowns: Vec<Vec<Option<Instant>>>,
    disabled_keys: Vec<bool>,
}

pub struct KeyPool {
    keys: Vec<String>,
    models: Vec<String>,
    routing: Mutex<Routing>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Route {
    pub key: usize,
    pub model: usize,
}

impl KeyPool {
    pub fn new(keys: Vec<String>, models: Vec<String>) -> Self {
        let routing = Routing {
            active_key: 0,
            last_model: None,
            cooldowns: vec![vec![None; models.len()]; keys.len()],
            disabled_keys: vec![false; keys.len()],
        };
        Self { keys, models, routing: Mutex::new(routing) }
    }

    pub fn len(&self) -> usize { self.keys.len() }
    pub fn is_empty(&self) -> bool { self.keys.is_empty() }
    pub fn models(&self) -> &[String] { &self.models }
    /// The raw keys, for the probe only. Never serialise these.
    pub fn keys(&self) -> &[String] { &self.keys }
    pub fn key(&self, route: Route) -> &str { &self.keys[route.key] }
    pub fn model(&self, route: Route) -> &str { &self.models[route.model] }

    pub fn next(&self, attempted: &HashSet<Route>) -> Option<Route> {
        self.next_at(attempted, Instant::now())
    }

    fn next_at(&self, attempted: &HashSet<Route>, now: Instant) -> Option<Route> {
        let mut routing = lock(&self.routing, "provider routing");
        for offset in 0..self.keys.len() {
            let key = (routing.active_key + offset) % self.keys.len();
            if routing.disabled_keys[key] { continue; }
            for model in 0..self.models.len() {
                let route = Route { key, model };
                let ready = routing.cooldowns[key][model].map_or(true, |until| until <= now);
                if ready && !attempted.contains(&route) {
                    routing.active_key = key;
                    return Some(route);
                }
            }
        }
        None
    }

    pub fn cooldown(&self, route: Route, duration: Duration) {
        self.cooldown_at(route, duration, Instant::now());
    }

    fn cooldown_at(&self, route: Route, duration: Duration, now: Instant) {
        let until = now + duration;
        let mut routing = lock(&self.routing, "provider routing");
        let current = &mut routing.cooldowns[route.key][route.model];
        // A late concurrent failure must not shorten another request's cooldown.
        *current = Some(current.map_or(until, |previous| previous.max(until)));
    }

    pub fn disable_key(&self, route: Route) {
        lock(&self.routing, "provider routing").disabled_keys[route.key] = true;
    }

    pub fn succeeded(&self, route: Route) {
        // Do not clear a concurrent 429 or rewind the active key on a late success.
        lock(&self.routing, "provider routing").last_model = Some(route.model);
    }

    pub fn status(&self) -> Value {
        let routing = lock(&self.routing, "provider routing");
        let now = Instant::now();
        let cooling_down = routing.cooldowns.iter().enumerate().map(|(key, entries)| {
            json!({
                "key_slot": key + 1,
                "disabled": routing.disabled_keys[key],
                "models": entries.iter().enumerate().filter_map(|(model, until)| {
                    until.filter(|until| *until > now).map(|until| json!({
                        "model": self.models[model],
                        "retry_after_seconds": (until - now).as_secs().saturating_add(1),
                    }))
                }).collect::<Vec<_>>(),
            })
        }).collect::<Vec<_>>();
        json!({
            "strategy": "models-first-sticky-key",
            "active_key_slot": if self.keys.is_empty() { None } else { Some(routing.active_key + 1) },
            "last_successful_model": routing.last_model.map(|model| &self.models[model]),
            "keys": cooling_down,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_sixth_key_trims_and_deduplicates_without_requiring_previous_slots() {
        let keys = configured_keys(|name| match name {
            "GROQ_API_KEY_2" => Some(" test ".into()),
            "GROQ_API_KEY_3" => Some("test".into()),
            "GROQ_API_KEY_4" => Some("   ".into()),
            "GROQ_API_KEY_6" => Some("sixth".into()),
            _ => None,
        });
        assert_eq!(keys, vec!["test", "sixth"]);
        assert_eq!(configured_models(None, Some(DEFAULT_MODELS[1])), vec![
            DEFAULT_MODELS[1], DEFAULT_MODELS[0], DEFAULT_MODELS[2],
        ]);
        assert_eq!(configured_models(Some(" a, b,a, "), Some("ignored")), vec!["a", "b"]);
        assert_eq!(configured_models(Some(" , "), None).len(), 3);
    }

    /// The failover chain must contain only things that can hold a conversation. A classifier
    /// at the end of it answers a different question than the one that was asked.
    #[test]
    fn the_fallback_chain_holds_chat_models_only() {
        assert!(!DEFAULT_MODELS.is_empty());
        assert_eq!(DEFAULT_MODELS[0], "openai/gpt-oss-120b", "best first");
        for model in DEFAULT_MODELS {
            assert!(!model.contains("safeguard"), "{model} is a classifier, not a chat model");
        }
    }

    #[test]
    fn exhausts_models_before_keys_and_retains_cooldowns_across_requests() {
        let pool = KeyPool::new(vec!["secret-first-key".into(), "secret-second-key".into()], vec!["a".into(), "b".into()]);
        let now = Instant::now();
        let fresh = HashSet::new();
        let first = Route { key: 0, model: 0 };
        let fallback = Route { key: 0, model: 1 };
        assert_eq!(pool.next_at(&fresh, now), Some(first));
        pool.succeeded(first);
        assert_eq!(pool.next_at(&fresh, now), Some(first), "success must not round-robin keys");
        pool.cooldown_at(first, Duration::from_secs(30), now);
        assert_eq!(pool.next_at(&fresh, now), Some(fallback));
        pool.cooldown_at(fallback, Duration::from_secs(30), now);
        assert_eq!(pool.next_at(&fresh, now), Some(Route { key: 1, model: 0 }));
        assert_eq!(pool.next_at(&fresh, now), Some(Route { key: 1, model: 0 }));
        for model in 0..2 { pool.cooldown_at(Route { key: 1, model }, Duration::from_secs(30), now); }
        assert_eq!(pool.next_at(&fresh, now), None);
        assert_eq!(pool.next_at(&fresh, now + Duration::from_secs(31)), Some(Route { key: 1, model: 0 }));
    }

    #[test]
    fn recovery_invalid_keys_and_attempt_bounds() {
        let pool = KeyPool::new(vec!["secret-first-key".into(), "secret-second-key".into()], vec!["a".into(), "b".into()]);
        let first = Route { key: 0, model: 0 };
        let now = Instant::now();
        pool.cooldown_at(first, Duration::from_secs(30), now);
        pool.cooldown_at(first, Duration::from_secs(1), now);
        assert_eq!(pool.next_at(&HashSet::new(), now + Duration::from_secs(2)), Some(Route { key: 0, model: 1 }));
        assert_eq!(pool.next_at(&HashSet::new(), now + Duration::from_secs(31)), Some(first));
        pool.disable_key(first);
        assert_eq!(pool.next_at(&HashSet::new(), now), Some(Route { key: 1, model: 0 }));
        let attempted = (0..2).map(|model| Route { key: 1, model }).collect();
        assert_eq!(pool.next_at(&attempted, now), None);
        assert!(KeyPool::new(vec![], vec![]).next(&HashSet::new()).is_none());
        assert!(!pool.status().to_string().contains("secret-first-key"));
    }
}
