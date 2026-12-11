//! Mosh brain — Groq streaming client.
//!
//! Tries each configured model on a sticky key before rotating up to six keys; opens a
//! streaming chat completion, and parses the Groq SSE byte stream into word
//! tokens so the server can emit a smooth, word-by-word stream to the UI.

use std::collections::HashSet;
use std::time::Duration;

pub use crate::groq_pool::KeyPool;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::AppState;

pub const GROQ_DEFAULT_URL: &str = "https://api.groq.com/openai/v1/chat/completions";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatMsg {
    pub role: String,
    pub content: String,
}

/// One completion attempt across a provider's pool.
///
/// The request shape travels as one `Settings` rather than as loose scalars: settings that
/// decide how a model is sampled are read together, and three positional arguments that all
/// happen to be small numbers is how a `pinned` ends up passed as a `max_tokens`.
pub async fn request_completion(
    pool: &KeyPool,
    url: &str,
    messages: &[ChatMsg],
    stream: bool,
    settings: &crate::provider::Settings,
    provider: &str,
) -> Result<crate::provider::Served, String> {
    if pool.is_empty() {
        return Err(format!("No {provider} API keys are configured"));
    }
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(90))
        .build().map_err(|_| "Could not initialize Groq HTTP client".to_string())?;
    let mut attempted = HashSet::new();
    let mut last_error = "All configured key/model routes are cooling down or disabled. Retry after their quota reset.".to_string();
    let pinned = settings.pinned_model;
    while let Some(route) = pool.next(&attempted).filter(|route| !pinned || route.model == 0) {
        attempted.insert(route);
        let response = client.post(url).bearer_auth(pool.key(route)).json(&json!({
            "model": pool.model(route),
            "messages": messages,
            "stream": stream,
            "temperature": settings.temperature,
            "max_completion_tokens": settings.max_tokens,
        })).send().await;
        let response = match response {
            Ok(response) => response,
            Err(_) => {
                // No bytes have been delivered to our caller yet. A brief
                // route cooldown bounds retries without permanently disabling it.
                pool.cooldown(route, Duration::from_secs(5));
                last_error = "Groq connection failed before a response opened".into();
                continue;
            }
        };
        if response.status().is_success() {
            pool.succeeded(route);
            // Which model answered is part of the answer: the pool fails over silently, so a
            // weaker model or a different one than last turn is otherwise indistinguishable
            // from the same one being worse. The id is not a secret; the key slot is.
            let model = pool.model(route).to_string();
            return Ok(crate::provider::Served { response, model });
        }
        let status = response.status();
        let headers = response.headers().clone();
        let text = response.text().await.unwrap_or_default();
        let error: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        let code = error.pointer("/error/code").and_then(Value::as_str).unwrap_or("");
        // Never log/return provider error bodies: they can contain prompt text,
        // account identifiers or echoed credentials. Route indices are not keys.
        last_error = format!("{provider} HTTP {} on model {} (key slot {})", status.as_u16(), pool.model(route), route.key + 1);
        match status.as_u16() {
            429 => {
                let delay = crate::rate_limit::rate_limit_delay(&headers, &error);
                pool.cooldown(route, delay);
                last_error.push_str(&format!("; quota retry in {} seconds", delay.as_secs()));
            }
            // Arena reports an exhausted or expired balance as 402 and a revoked key as
            // 401. Neither improves on retry, so the key is retired rather than cooled.
            402 => {
                // Arena reports an exhausted or expired balance as 402.
                pool.disable_key(route);
                last_error.push_str("; this account has no credit left or its balance expired, so it was retired");
            }
            401 => pool.disable_key(route),
            403 if code == "invalid_api_key" => pool.disable_key(route),
            403 | 404 => pool.cooldown(route, Duration::from_secs(300)),
            400 if matches!(code, "model_not_found" | "model_decommissioned" | "model_not_available") => {
                pool.cooldown(route, Duration::from_secs(300));
            }
            // The conversation, not the model, is the problem: another route may have the
            // window for it. Cooldown is short because a shorter transcript would fit.
            status if crate::prompts::is_context_overflow(status) => {
                pool.cooldown(route, Duration::from_secs(30));
                last_error.push_str(
                    "; the conversation is larger than this model's context window",
                );
            }
            500..=599 | 408 => pool.cooldown(route, Duration::from_secs(5)),
            // Any remaining "this key is finished" code retires it rather than cooling it.
            _ if crate::provider::is_key_exhausted(code) => {
                pool.disable_key(route);
                last_error.push_str("; this key was retired");
            }
            // A rejected request shape is our fault, not the account's: on a pinned tier
            // retrying would just repeat the same rejected request and bill for it.
            _ if pinned && crate::provider::is_request_problem(code) => {
                return Err(format!("{last_error}. The provider rejected the request shape: {code}"));
            }
            // Whatever else the provider rejected, retrying the identical request on the next
            // route is the only cheap attempt left; say what actually happened rather than
            // sending the person to "check request parameters" they never wrote.
            _ => return Err(format!("{last_error}. {}", rejection_hint(status.as_u16(), code))),
        }
        log::warn!("{}; trying the next available model before another key", last_error);
    }
    Err(format!(
        "No {provider} route available ({} keys, {} models). {last_error}",
        pool.len(),
        pool.models().len()
    ))
}

/// One sentence about a rejected request, derived from the status and the error *code* only.
///
/// The provider's own message is never repeated: a rejected body can echo the API key and the
/// prompt, and `tests/groq_failover.py` fails the build if either reaches the caller. What can be
/// said without the body is still worth much more than "check request parameters" — a person
/// never wrote any parameters.
fn rejection_hint(status: u16, code: &str) -> &'static str {
    match (status, code) {
        (413, _) => {
            "The conversation is larger than this model's context window; older turns are dropped \
             from what is sent, so the next message fits."
        }
        (_, "model_not_found" | "model_decommissioned" | "model_not_available") => {
            "This model is not available on the account."
        }
        (400, _) => "The provider rejected the request shape; the message was not changed by Mosh.",
        (401 | 403, _) => "The provider refused the credentials for this key.",
        _ => "Request rejected; check message size, model access and request parameters.",
    }
}

/// Non-streaming completion: returns the full assistant message text. Used by
/// agents (e.g. the WhatsApp support agent) that need the whole reply at once,
/// not a word-by-word stream.
pub async fn complete_text(
    state: &AppState,
    messages: &[ChatMsg],
) -> Result<String, String> {
    complete_text_as(state, crate::provider::Role::Thinking, messages).await
}

/// The same completion, but through a named role.
///
/// This exists because the choice was previously not a choice: every caller went through
/// [`complete_text`], which hard-coded the thinking route, so the workforce agents — the ones
/// that write pages — ran on the cheap planning provider no matter which tier was picked. Their
/// Arena account was configured, reachable, and never used for the work it was bought for.
///
/// The role is a parameter rather than a heuristic because a wrong guess is expensive in a way a
/// wrong default is not: `Role::parse` refuses an unknown role for the same reason (see
/// `provider.rs`), and a substring test on the message would spend a heavy request on
/// "explain this code to me".
pub async fn complete_text_as(
    state: &AppState,
    role: crate::provider::Role,
    messages: &[ChatMsg],
) -> Result<String, String> {
    let mut messages = crate::prompts::fit_to_context(messages.to_vec());
    let mut full = String::new();
    for attempt in 0..=MAX_CONTINUATIONS {
        let (text, reason) = complete_once(state, role, &messages).await?;
        full.push_str(&text);
        match reason.as_str() {
            "stop" => return Ok(full),
            "length" if attempt < MAX_CONTINUATIONS => {
                // The answer so far is part of the transcript now, so it is part of the budget:
                // a long page continued three times would otherwise walk into a 413 of its own.
                messages.push(ChatMsg { role: "assistant".into(), content: text });
                messages.push(ChatMsg { role: "user".into(), content: CONTINUE_PROMPT.into() });
                messages = crate::prompts::fit_to_context(messages);
            }
            _ => return Err(format!("Model response incomplete ({reason}); please request a smaller section.")),
        }
    }
    unreachable!()
}

async fn complete_once(
    state: &AppState,
    wanted: crate::provider::Role,
    messages: &[ChatMsg],
) -> Result<(String, String), String> {
    // `route_for` falls back coding -> thinking when no coding account exists, and reports which
    // route it actually used, so settings follow the account that will serve the request rather
    // than the one that was asked for.
    let (role, account) = state.providers.route_for(wanted).ok_or_else(|| match wanted {
        crate::provider::Role::Coding => {
            "No provider is configured for coding work (set ARENA_API_KEY_1, or GROQ_API_KEY_1 to \
             fall back)"
        }
        crate::provider::Role::Thinking => {
            "No thinking provider is configured (set GROQ_API_KEY_1)"
        }
    })?;
    let settings = crate::provider::Settings::for_role(role);
    let served = crate::provider::open(account, &settings, messages, false).await?;
    let value: Value = served
        .response
        .json()
        .await
        .map_err(|_| "Invalid completion JSON".to_string())?;
    let text = value.pointer("/choices/0/message/content").and_then(Value::as_str).unwrap_or("").to_string();
    let reason = value.pointer("/choices/0/finish_reason").and_then(Value::as_str).unwrap_or("unknown").to_string();
    Ok((text, reason))
}

pub const MAX_CONTINUATIONS: usize = 3;
pub const CONTINUE_PROMPT: &str = "Continue exactly from where your previous response stopped. Do not repeat earlier text or add a preamble. Finish the original answer, including any unfinished code block.";

#[derive(Debug, PartialEq)]
pub enum StreamEvent {
    Text(String),
    Finished(String),
}

pub async fn word_stream(
    resp: reqwest::Response,
) -> impl futures_util::Stream<Item = Result<StreamEvent, String>> + Unpin + 'static {
    decode_stream(resp.bytes_stream())
}

fn decode_stream<S, E>(chunks: S) -> impl futures_util::Stream<Item = Result<StreamEvent, String>> + Unpin
where
    S: futures_util::Stream<Item = Result<actix_web::web::Bytes, E>> + Unpin,
    E: std::fmt::Display,
{
    Box::pin(async_stream::stream! {
        let mut chunks = chunks;
        let mut decoder = crate::sse::Decoder::default();
        loop {
            let (events, eof) = match chunks.next().await {
                Some(Ok(bytes)) => (decoder.push(&bytes), false),
                Some(Err(err)) => {
                    yield Err(format!("Response interrupted: {err}. Please ask Mosh to continue."));
                    return;
                }
                None => (decoder.finish(), true),
            };
            let events = match events {
                Ok(events) => events,
                Err(err) => { yield Err(err); return; }
            };
            for data in events {
                if data == "[DONE]" {
                    yield Err("Response ended without a completion reason. Please ask Mosh to continue.".into());
                    return;
                }
                let value: Value = match serde_json::from_str(&data) {
                    Ok(value) => value,
                    Err(err) => { yield Err(format!("Invalid response event: {err}")); return; }
                };
                if let Some(err) = value.get("error") {
                    yield Err(format!("Model stream error: {err}"));
                    return;
                }
                if let Some(text) = value.pointer("/choices/0/delta/content").and_then(Value::as_str) {
                    yield Ok(StreamEvent::Text(text.to_string()));
                }
                if let Some(reason) = value.pointer("/choices/0/finish_reason").and_then(Value::as_str) {
                    yield Ok(StreamEvent::Finished(reason.to_string()));
                    return;
                }
            }
            if eof {
                yield Err("Response connection closed before completion. Please ask Mosh to continue.".into());
                return;
            }
        }
    })
}

#[cfg(test)]
mod stream_tests {
    use super::*;
    use actix_web::web::Bytes;

    /// The moved clock is still wired the way the request loop expects: through the module, with
    /// the header precedence the provider's docs describe.
    #[test]
    fn quota_headers_route_through_the_rate_limit_module() {
        use crate::rate_limit::rate_limit_delay;
        use reqwest::header::{HeaderMap, HeaderValue};
        let mut headers = HeaderMap::new();
        headers.insert("x-ratelimit-reset-tokens", HeaderValue::from_static("2m3s"));
        assert_eq!(rate_limit_delay(&headers, &Value::Null).as_secs(), 123);
    }

    async fn decode(input: &str) -> Vec<Result<StreamEvent, String>> {
        // One byte at a time exercises UTF-8 and frame fragmentation.
        let chunks = input.as_bytes().iter().map(|b| Ok::<_, String>(Bytes::from(vec![*b]))).collect::<Vec<_>>();
        decode_stream(futures_util::stream::iter(chunks)).collect().await
    }

    #[tokio::test]
    async fn preserves_unicode_and_finish_reason() {
        let events = decode("data: {\"choices\":[{\"delta\":{\"content\":\"مرحبا 🌍\"}}]}\r\n\r\ndata: {\"choices\":[{\"finish_reason\":\"length\"}]}").await;
        assert_eq!(events, vec![Ok(StreamEvent::Text("مرحبا 🌍".into())), Ok(StreamEvent::Finished("length".into()))]);
    }

    #[tokio::test]
    async fn unexpected_eof_is_not_success() {
        let events = decode("data: {\"choices\":[{\"delta\":{\"content\":\"partial\"}}]}\n\n").await;
        assert_eq!(events[0], Ok(StreamEvent::Text("partial".into())));
        assert!(events.last().unwrap().is_err());
        assert!(decode("data: [DONE]\n\n").await[0].is_err());
    }

    #[tokio::test]
    async fn provider_errors_and_transport_errors_are_visible() {
        assert!(decode("data: {\"error\":{\"message\":\"rate limited\"}}\n\n").await[0].is_err());
        let chunks = futures_util::stream::iter(vec![Err::<Bytes, _>("connection reset")]);
        let events = decode_stream(chunks).collect::<Vec<_>>().await;
        assert!(events[0].as_ref().unwrap_err().contains("connection reset"));
    }

    /// "Check request parameters" is not a sentence a person can act on: they never wrote any.
    /// Nothing derived from the provider's body may appear — it can echo the key and the prompt.
    #[test]
    fn a_rejected_request_is_explained_without_repeating_the_provider_body() {
        assert!(rejection_hint(413, "").contains("context window"));
        assert!(rejection_hint(400, "").contains("rejected the request shape"));
        assert!(rejection_hint(404, "model_not_found").contains("not available"));
        assert!(rejection_hint(401, "").contains("credentials"));
        assert!(rejection_hint(503, "").contains("check message size"));
    }
}
