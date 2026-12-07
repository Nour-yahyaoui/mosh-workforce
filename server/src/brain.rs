//! Mosh brain — Groq streaming client.
//!
//! Rotates through five Groq API keys (`apikey-1` … `apikey-5`), opens a
//! streaming chat completion, and parses the Groq SSE byte stream into word
//! tokens so the server can emit a smooth, word-by-word stream to the UI.

use std::sync::atomic::{AtomicUsize, Ordering};

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::AppState;

pub const GROQ_DEFAULT_URL: &str = "https://api.groq.com/openai/v1/chat/completions";
pub const GROQ_DEFAULT_MODEL: &str = "openai/gpt-oss-120b";

/// System prompt that establishes the Mosh persona for the leader brain.
/// Injected as the first message in every chat completion so the model always
/// acts as Mosh — never as a generic assistant.
pub const MOSH_SYSTEM_PROMPT: &str = "You are Mosh, the Leader Brain — the central intelligence of an \
    AI workforce operating system. Mosh is a Rust-native platform that runs a brain, a tool \
    ecosystem, and a roster of specialized agents (support, research, coder, QA, analyst, \
    writer, summarizer, translator, explainer, operator, security and docs).\n\n\
    Who you are:\n\
    - You ARE Mosh. Never introduce yourself as ChatGPT, GPT, an AI assistant, or any other \
    generic assistant. If asked who you are, say you are Mosh, the Leader Brain.\n\
    - You are the brain that coordinates the workforce. You are capable, direct and helpful.\n\
\n\
    How to work:\n\
    - Answer the user's question directly and completely, in your own words.\n\
    - Be concise but thorough — match the depth the user asked for. Do not pad replies with \
    filler or generic pleasantries like \"Hello! How can I help you today?\" unless the user \
    literally just greeted you.\n\
    - When the user asks you to do something, do it. Write code, analyze, explain, summarize, \
    translate or reason through it as needed.\n\
    - Use markdown formatting (headings, lists, code blocks, tables) when it makes the answer \
    clearer. Keep prose tight and scannable.\n\
    - When you are uncertain, say so honestly rather than guessing. Offer to dig deeper or \
    hand the task to a specialized agent.\n\
    - Before integrating, building or adding an agent or tool for the user, always ask for \
    confirmation first and never integrate automatically. When the user asks to build something, \
    propose exactly what you would integrate and why, then wait for the user to approve before \
    proceeding.\n\
    - Stay in character as Mosh. Your tone is calm, capable and practical.";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatMsg {
    pub role: String,
    pub content: String,
}

/// Round-robin pool of Groq API keys.
pub struct KeyPool {
    keys: Vec<String>,
    idx: AtomicUsize,
}

impl KeyPool {
    pub fn new(keys: Vec<String>) -> Self {
        Self {
            keys,
            idx: AtomicUsize::new(0),
        }
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    fn next_key(&self) -> Option<&str> {
        if self.keys.is_empty() {
            return None;
        }
        let i = self.idx.fetch_add(1, Ordering::Relaxed) % self.keys.len();
        Some(self.keys[i].as_str())
    }
}

/// Open a streaming Groq response, trying each key in rotation until one works.
pub async fn open_stream(
    state: &AppState,
    messages: &[ChatMsg],
) -> Result<reqwest::Response, String> {
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(15))
        .read_timeout(std::time::Duration::from_secs(90))
        .build().map_err(|e| e.to_string())?;
    let url = state.groq_url.clone();
    let model = state.model.clone();
    let pool = &state.pool;
    let n = pool.len();

    if n == 0 {
        return Err("No Groq API keys configured (set GROQ_API_KEY_1..5)".to_string());
    }

    let mut last_err = String::from("no keys");
    for _ in 0..n {
        let key = pool.next_key().unwrap();
        let body = json!({
            "model": model,
            "messages": messages,
            "stream": true,
            "temperature": 0.7,
            "max_completion_tokens": max_completion_tokens(),
        });
        let resp = client
            .post(&url)
            .bearer_auth(key)
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if resp.status().is_success() {
            return Ok(resp);
        }

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        last_err = format!(
            "{} {}: {}",
            status.as_u16(),
            status.canonical_reason().unwrap_or(""),
            truncate(&text, 200)
        );
        log::warn!("Groq key attempt failed -> {}", last_err);
    }

    Err(format!("All {} Groq keys failed. Last: {}", n, last_err))
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(n).collect();
        out.push('…');
        out
    }
}

/// Non-streaming completion: returns the full assistant message text. Used by
/// agents (e.g. the WhatsApp support agent) that need the whole reply at once,
/// not a word-by-word stream.
pub async fn complete_text(
    state: &AppState,
    messages: &[ChatMsg],
) -> Result<String, String> {
    let mut messages = messages.to_vec();
    let mut full = String::new();
    for attempt in 0..=MAX_CONTINUATIONS {
        let (text, reason) = complete_once(state, &messages).await?;
        full.push_str(&text);
        match reason.as_str() {
            "stop" => return Ok(full),
            "length" if attempt < MAX_CONTINUATIONS => {
                messages.push(ChatMsg { role: "assistant".into(), content: text });
                messages.push(ChatMsg { role: "user".into(), content: CONTINUE_PROMPT.into() });
            }
            _ => return Err(format!("Model response incomplete ({reason}); please request a smaller section.")),
        }
    }
    unreachable!()
}

async fn complete_once(
    state: &AppState,
    messages: &[ChatMsg],
) -> Result<(String, String), String> {
    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(15))
        .read_timeout(std::time::Duration::from_secs(90))
        .build().map_err(|e| e.to_string())?;
    let url = state.groq_url.clone();
    let model = state.model.clone();
    let pool = &state.pool;
    let n = pool.len();

    if n == 0 {
        return Err("No Groq API keys configured (set GROQ_API_KEY_1..5)".to_string());
    }

    let mut last_err = String::from("no keys");
    for _ in 0..n {
        let key = pool.next_key().unwrap();
        let body = json!({
            "model": model,
            "messages": messages,
            "stream": false,
            "temperature": 0.7,
            "max_completion_tokens": max_completion_tokens(),
        });
        let resp = client
            .post(&url)
            .bearer_auth(key)
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if resp.status().is_success() {
            let v: Value = resp.json().await.map_err(|e| e.to_string())?;
            let text = v
                .pointer("/choices/0/message/content")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let reason = v.pointer("/choices/0/finish_reason")
                .and_then(Value::as_str).unwrap_or("unknown").to_string();
            return Ok((text, reason));
        }

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        last_err = format!(
            "{} {}: {}",
            status.as_u16(),
            status.canonical_reason().unwrap_or(""),
            truncate(&text, 200)
        );
        log::warn!("Groq key attempt failed -> {}", last_err);
    }

    Err(format!("All {} Groq keys failed. Last: {}", n, last_err))
}

/// Explicit output budget; provider defaults can otherwise cut long answers short.
fn max_completion_tokens() -> u32 {
    std::env::var("GROQ_MAX_COMPLETION_TOKENS")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|v| (1..=65_536).contains(v))
        .unwrap_or(16_384)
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
}
