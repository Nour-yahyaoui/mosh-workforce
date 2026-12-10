//! Provider registry: which account and model serves which kind of work.
//!
//! Mosh does not use one model for everything. Two roles are defined, and the routing
//! policy differs because their failure modes differ:
//!
//! - [`Role::Thinking`] — planning, reasoning, explanation. Groq's free-tier keys are
//!   cheap and fast, so a wide model-first pool is correct: try every model on one key
//!   before spending another key.
//! - [`Role::Coding`] — the heavy work: whole-file generation, long diffs, refactors.
//!   Arena's router is capable but expensive and, crucially, Arena never falls back to
//!   another model itself. So the coding route is *pinned* to one model and does not
//!   rotate: rotating there would silently multiply cost onto the wrong account.
//!
//! Arena is deliberately never the default. Its promotional balance is a fixed pot that
//! expires, and a single frontier task can cost tens of dollars; the thinking route stays
//! on Groq and Arena is treated as the escalation tier.
//!
//! Nothing here reads a key value into a log line or an HTTP response: only slot counts
//! and route names are ever exposed.

use serde_json::{json, Value};

use crate::brain::ChatMsg;
use crate::groq_pool::{self, KeyPool};

/// What a request is for. The role decides which provider account is allowed to serve it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Planning, reasoning, summarising, explaining.
    Thinking,
    /// Heavy generation: code, diffs, long structured output.
    Coding,
}

impl Role {
    /// Parse the `role` field of a chat request. Unknown values are rejected rather than
    /// quietly downgraded, so a typo cannot send heavy work to the cheap provider.
    pub fn parse(value: Option<&str>) -> Result<Role, String> {
        match value.map(str::trim) {
            None | Some("") | Some("thinking") | Some("reasoning") => Ok(Role::Thinking),
            Some("coding") | Some("code") => Ok(Role::Coding),
            Some(other) => Err(format!(
                "Unknown role '{other}'. Use 'thinking' for planning or 'coding' for heavy work."
            )),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Role::Thinking => "thinking",
            Role::Coding => "coding",
        }
    }
}

/// Arena's router model. Router mode is the only one that spends promotional credit,
/// and it hides the underlying model, so it is the right default for a coding tier.
pub const ARENA_ROUTER_MODEL: &str = "coding-router-preview";
/// Arena's OpenAI-compatible base; the chat endpoint is `/chat/completions` under it.
pub const ARENA_DEFAULT_URL: &str = "https://api.arena.ai/v1";

/// One provider account with the models it may serve.
/// Not `Debug` on purpose: `KeyPool` holds the key values, and a derived `Debug`
/// would be one `dbg!` away from printing them into a log line.
#[derive(Clone)]
pub struct ProviderAccount {
    pub name: String,
    pub url: String,
    pub pool: std::sync::Arc<KeyPool>,
}

impl ProviderAccount {
    /// Build an account from an environment lookup, so tests can inject a map.
    pub fn from_env(
        name: &str,
        prefix: &str,
        default_url: &str,
        default_models: &[&str],
        get: impl FnMut(&str) -> Option<String>,
    ) -> Option<ProviderAccount> {
        let mut get = get;
        let keys = groq_pool::configured_keys_for(prefix, &mut get);
        if keys.is_empty() {
            return None;
        }
        let models = groq_pool::configured_models_for(prefix, default_models, &mut get);
        let url = get(&format!("{prefix}_BASE_URL"))
            .map(|url| url.trim().to_owned())
            .filter(|url| !url.is_empty())
            .unwrap_or_else(|| default_url.to_owned());
        Some(ProviderAccount {
            name: name.to_owned(),
            url,
            pool: std::sync::Arc::new(KeyPool::new(keys, models)),
        })
    }

    /// The chat-completions endpoint. Accepts a base URL (`/v1`) as well as a full path,
    /// because every provider documents it differently.
    pub fn chat_url(&self) -> String {
        let base = self.url.trim_end_matches('/');
        if base.ends_with("/chat/completions") {
            base.to_owned()
        } else {
            format!("{base}/chat/completions")
        }
    }
}

/// Every configured provider, by role.
///
/// `Clone` shares the same pools (each holds an `Arc`), so a per-account workspace sees
/// the same routing state and cooldowns as the root one.
#[derive(Clone)]
pub struct Registry {
    thinking: Option<ProviderAccount>,
    coding: Option<ProviderAccount>,
}

impl Registry {
    pub fn new(thinking: Option<ProviderAccount>, coding: Option<ProviderAccount>) -> Self {
        Self { thinking, coding }
    }

    pub fn account(&self, role: Role) -> Option<&ProviderAccount> {
        match role {
            Role::Thinking => self.thinking.as_ref(),
            Role::Coding => self.coding.as_ref(),
        }
    }

    /// A role with no account of its own falls back to the thinking account: the user
    /// still gets an answer, and `/api/providers` says which route actually ran.
    pub fn route_for(&self, role: Role) -> Option<(Role, &ProviderAccount)> {
        match role {
            Role::Coding => self
                .coding
                .as_ref()
                .map(|account| (Role::Coding, account))
                .or_else(|| self.thinking.as_ref().map(|account| (Role::Thinking, account))),
            Role::Thinking => self.thinking.as_ref().map(|account| (Role::Thinking, account)),
        }
    }

    /// Health without secrets: names, model lists, slot counts and cooldowns only.
    pub fn describe(&self) -> Value {
        let describe = |role: Role, account: &ProviderAccount| {
            let pool = &account.pool;
            json!({
                "role": role.id(),
                "provider": account.name,
                "url": account.url,
                "models": pool.models(),
                "keys": pool.len(),
                "routing": pool.status(),
            })
        };
        let mut thinking = Vec::new();
        let mut coding = Vec::new();
        if let Some(account) = &self.thinking {
            thinking.push(describe(Role::Thinking, account));
        }
        if let Some(account) = &self.coding {
            coding.push(describe(Role::Coding, account));
        }
        json!({
            "thinking": thinking,
            "coding": coding,
            "coding_falls_back_to_thinking": self.coding.is_none(),
            "configured": self.thinking.is_some() || self.coding.is_some(),
        })
    }
}

/// `/v1/models` returns a `data` array of `{ "id": ... }` objects.
pub fn parse_model_ids(body: &Value) -> Result<Vec<String>, String> {
    let list = body
        .get("data")
        .and_then(Value::as_array)
        .ok_or("Provider returned no model list")?;
    Ok(list
        .iter()
        .filter_map(|entry| entry.get("id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect())
}

/// Send one chat completion through an account, honouring its role's routing policy.
///
/// Returns the open HTTP response so a streaming caller can consume it directly.
pub async fn open(
    account: &ProviderAccount,
    settings: &Settings,
    messages: &[ChatMsg],
    stream: bool,
) -> Result<reqwest::Response, String> {
    crate::brain::request_completion(
        &account.pool,
        &account.chat_url(),
        messages,
        stream,
        settings.max_tokens,
        settings.pinned_model,
        settings.temperature,
        account.name.as_str(),
    )
    .await
}

/// Request-shaping settings that travel with a role.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub max_tokens: u32,
    /// Pin every attempt to this model instead of rotating. Arena needs this: it never
    /// falls back on its own, and rotating would spread one failure across the balance.
    pub pinned_model: bool,
    /// How much the model is allowed to wander. A conversation reads better warm; code that
    /// is written warm is code that invents a function name on the second attempt.
    pub temperature: f32,
}

impl Settings {
    pub fn for_role(role: Role) -> Settings {
        let temperature = match role {
            Role::Thinking => crate::sampling::temperature_from_env("MOSH_TEMP_THINKING", 0.6),
            Role::Coding => crate::sampling::temperature_from_env("MOSH_TEMP_CODING", 0.2),
        };
        Settings {
            max_tokens: brain_max_tokens(),
            // Arena bills per task; a bounded request is mandatory and unpinned routing
            // is not allowed.
            pinned_model: matches!(role, Role::Coding),
            temperature,
        }
    }
}

/// Explicit output budget; provider defaults can otherwise cut long answers short, and
/// Arena rejects an unbounded request outright.
fn brain_max_tokens() -> u32 {
    std::env::var("GROQ_MAX_COMPLETION_TOKENS")
        .ok()
        .and_then(|value| value.parse().ok())
        .filter(|value| (1..=65_536).contains(value))
        .unwrap_or(16_384)
}

/// Arena failure codes that mean "this key is finished, stop trying it".
pub fn is_key_exhausted(code: &str) -> bool {
    matches!(
        code,
        "insufficient_credits"
            | "out_of_credits"
            | "invalid_or_inactive_api_key"
            | "paid_credits_required"
    )
}

/// Arena failure codes that are the request's fault, not the account's.
pub fn is_request_problem(code: &str) -> bool {
    matches!(
        code,
        "billing_unbounded_request" | "model_not_allowed" | "insufficient_credits_for_request"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(keys: Vec<&str>, models: Vec<&str>) -> ProviderAccount {
        ProviderAccount {
            name: "arena".into(),
            url: "https://api.arena.ai/v1".into(),
            pool: std::sync::Arc::new(KeyPool::new(
                keys.into_iter().map(str::to_owned).collect(),
                models.into_iter().map(str::to_owned).collect(),
            )),
        }
    }

    #[test]
    fn role_parsing_is_strict_about_typos() {
        assert_eq!(Role::parse(None), Ok(Role::Thinking));
        assert_eq!(Role::parse(Some("")), Ok(Role::Thinking));
        assert_eq!(Role::parse(Some("thinking")), Ok(Role::Thinking));
        assert_eq!(Role::parse(Some("coding")), Ok(Role::Coding));
        assert!(Role::parse(Some("codeing")).is_err(), "a typo must not silently pick a role");
    }

    #[test]
    fn chat_url_accepts_base_and_full_paths() {
        let mut a = account(vec!["k"], vec!["m"]);
        assert_eq!(a.chat_url(), "https://api.arena.ai/v1/chat/completions");
        a.url = "https://api.arena.ai/v1/chat/completions".into();
        assert_eq!(a.chat_url(), "https://api.arena.ai/v1/chat/completions");
        a.url = "https://api.groq.com/openai/v1/chat/completions/".into();
        assert_eq!(a.chat_url(), "https://api.groq.com/openai/v1/chat/completions");
    }

    #[test]
    fn account_is_none_without_a_key_and_reads_prefixed_settings() {
        let none = ProviderAccount::from_env("arena", "ARENA", ARENA_DEFAULT_URL, &["m"], |_| None);
        assert!(none.is_none(), "an account with no key must not be built");
        let some = ProviderAccount::from_env(
            "arena",
            "ARENA",
            ARENA_DEFAULT_URL,
            &["m"],
            |name| match name {
                "ARENA_API_KEY_1" => Some(" key ".into()),
                "ARENA_MODELS" => Some("a, b".into()),
                "ARENA_BASE_URL" => Some("https://example.test/v1".into()),
                _ => None,
            },
        )
        .expect("an account with a key");
        assert_eq!(some.pool.len(), 1);
        assert_eq!(some.pool.models(), ["a".to_owned(), "b".to_owned()]);
        assert_eq!(some.url, "https://example.test/v1");
    }

    #[test]
    fn coding_route_falls_back_to_thinking_but_never_the_other_way() {
        let thinking = account(vec!["g"], vec!["groq-model"]);
        let coding = account(vec!["a"], vec!["arena-model"]);

        let both = Registry::new(Some(thinking.clone()), Some(coding.clone()));
        assert_eq!(both.route_for(Role::Coding).map(|(r, _)| r), Some(Role::Coding));
        assert_eq!(both.route_for(Role::Thinking).map(|(r, _)| r), Some(Role::Thinking));

        let thinking_only = Registry::new(Some(thinking), None);
        assert_eq!(
            thinking_only.route_for(Role::Coding).map(|(r, _)| r),
            Some(Role::Thinking),
            "heavy work must still run when the coding tier is not configured"
        );

        let coding_only = Registry::new(None, Some(coding));
        assert!(
            coding_only.route_for(Role::Thinking).is_none(),
            "planning must never be silently sent to the expensive provider"
        );
    }

    #[test]
    fn describe_exposes_health_without_secrets() {
        let registry = Registry::new(
            Some(account(vec!["groq-secret-key"], vec!["openai/gpt-oss-120b"])),
            Some(account(vec!["arena-secret-key"], vec!["coding-router-preview"])),
        );
        let text = registry.describe().to_string();
        assert!(!text.contains("secret-key"), "a key value must never be described");
        assert!(text.contains("coding-router-preview"));
        assert!(text.contains(r#""coding_falls_back_to_thinking":false"#));
    }

    #[test]
    fn arena_error_codes_are_classified() {
        for code in ["insufficient_credits", "out_of_credits", "invalid_or_inactive_api_key"] {
            assert!(is_key_exhausted(code), "{code} should retire the key");
        }
        assert!(!is_key_exhausted("rate_limit_exceeded"));
        assert!(is_request_problem("billing_unbounded_request"));
        assert!(!is_request_problem("upstream_error"));
    }

    #[test]
    fn model_list_parsing_ignores_junk_entries() {
        let body = json!({ "data": [{ "id": "a" }, { "nope": 1 }, { "id": "b" }] });
        assert_eq!(parse_model_ids(&body).unwrap(), vec!["a", "b"]);
        assert!(parse_model_ids(&json!({})).is_err());
    }

    #[test]
    fn coding_requests_are_pinned_and_thinking_requests_are_not() {
        assert!(!Settings::for_role(Role::Thinking).pinned_model);
        assert!(Settings::for_role(Role::Coding).pinned_model);
        assert!(Settings::for_role(Role::Coding).max_tokens > 0, "Arena requires a bound");
    }

    /// A chat model at 0.7 and a code model at 0.7 are not the same tool. These are the two
    /// defaults that make a reply read like conversation and an edit compile.
    #[test]
    fn roles_carry_their_own_sampling_temperature() {
        assert_eq!(Settings::for_role(Role::Thinking).temperature, 0.6);
        assert_eq!(Settings::for_role(Role::Coding).temperature, 0.2);
    }

    #[test]
    fn route_names_are_stable() {
        assert_eq!(Role::Thinking.id(), "thinking");
        assert_eq!(Role::Coding.id(), "coding");
    }
}
