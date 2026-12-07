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
    let client = reqwest::Client::new();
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
    let client = reqwest::Client::new();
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
            return Ok(text);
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

/// Parse a Groq SSE byte stream into word tokens (a word plus its trailing
/// whitespace), so the UI can animate one word at a time.
pub async fn word_stream(
    resp: reqwest::Response,
) -> impl futures_util::Stream<Item = String> + Unpin + 'static {
    let mut byte_stream = resp.bytes_stream();
    let mut line_buf = String::new();
    let mut word_buf = String::new();

    Box::pin(async_stream::stream! {
        while let Some(chunk) = byte_stream.next().await {
            match chunk {
                Ok(c) => line_buf.push_str(&String::from_utf8_lossy(&c)),
                Err(e) => {
                    log::error!("groq stream error: {}", e);
                    break;
                }
            }

            while let Some(pos) = line_buf.find('\n') {
                let raw: String = line_buf.drain(..=pos).collect();
                let line = raw.trim_end_matches(['\r', '\n']);
                if let Some(data) = line.strip_prefix("data: ") {
                    let data = data.trim();
                    if data == "[DONE]" {
                        if !word_buf.trim().is_empty() {
                            yield std::mem::take(&mut word_buf);
                        }
                        return;
                    }
                    if let Ok(v) = serde_json::from_str::<Value>(data) {
                        if let Some(content) =
                            v.pointer("/choices/0/delta/content").and_then(|x| x.as_str())
                        {
                            word_buf.push_str(content);
                            // Emit each complete word (with trailing whitespace).
                            while let Some(idx) = word_buf.find(|c: char| c.is_whitespace()) {
                                yield word_buf.drain(..=idx).collect::<String>();
                            }
                        }
                    }
                }
            }
        }

        if !word_buf.trim().is_empty() {
            yield std::mem::take(&mut word_buf);
        }
    })
}
