//! Mosh — Agents.
//!
//! Mosh ships with a growing workforce of specialized agents. Two are here:
//!
//! - [`SupportAgent`] — the first agent. Customer support over the WhatsApp
//!   Cloud API: receives inbound messages via a webhook, generates a reply with
//!   the Groq brain (support system prompt + per-contact memory), and sends it
//!   back through the WhatsApp Cloud API.
//! - [`ResearchAgent`] — the second agent. A research worker: given a topic or
//!   question it produces a structured research report with the Groq brain,
//!   keeping a short history of recent queries for context.
//!
//! Webhook + agent routes live in main.rs:
//!   - `GET  /webhook/whatsapp`         — WhatsApp webhook verification handshake
//!   - `POST /webhook/whatsapp`         — inbound WhatsApp messages (support agent)
//!   - `GET  /api/agents/status`        — agent configuration + liveness
//!   - `POST /api/agents/support/test`  — dev helper: generate a support reply
//!   - `POST /api/agents/research`      — run a research query, return a report

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::brain::{self, ChatMsg};
use crate::AppState;

/// WhatsApp Cloud API configuration (read from env).
pub struct WhatsAppConfig {
    pub phone_number_id: String,
    pub access_token: String,
    pub verify_token: String,
    pub graph_version: String,
    pub webhook_url: String,
}

impl WhatsAppConfig {
    /// Load from environment. Returns `None` if any required field is missing.
    pub fn from_env() -> Option<Self> {
        let phone_number_id = std::env::var("WHATSAPP_PHONE_NUMBER_ID").ok()?;
        let access_token = std::env::var("WHATSAPP_ACCESS_TOKEN").ok()?;
        let verify_token = std::env::var("WHATSAPP_VERIFY_TOKEN").ok()?;
        let graph_version =
            std::env::var("WHATSAPP_GRAPH_VERSION").unwrap_or_else(|_| "v23.0".to_string());
        let webhook_url = std::env::var("WHATSAPP_WEBHOOK_URL").unwrap_or_default();

        if phone_number_id.trim().is_empty()
            || access_token.trim().is_empty()
            || verify_token.trim().is_empty()
        {
            return None;
        }
        Some(Self {
            phone_number_id,
            access_token,
            verify_token,
            graph_version,
            webhook_url,
        })
    }

    /// Full Graph API messages endpoint.
    pub fn messages_url(&self) -> String {
        format!(
            "https://graph.facebook.com/{}/{}/messages",
            self.graph_version, self.phone_number_id
        )
    }
}

/// The customer support agent.
pub struct SupportAgent {
    pub whatsapp: Option<WhatsAppConfig>,
    /// Per-contact conversation memory, keyed by the sender's `wa_id`.
    pub conversations: Mutex<HashMap<String, Vec<ChatMsg>>>,
    /// Seen inbound message IDs (WhatsApp may redeliver webhooks).
    pub seen: Mutex<HashSet<String>>,
}

impl SupportAgent {
    pub fn new(whatsapp: Option<WhatsAppConfig>) -> Self {
        Self {
            whatsapp,
            conversations: Mutex::new(HashMap::new()),
            seen: Mutex::new(HashSet::new()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.whatsapp.is_some()
    }

    /// Webhook verification handshake. Returns the challenge to echo back if
    /// the mode is `subscribe` and the verify token matches.
    pub fn verify(&self, mode: &str, token: &str, challenge: &str) -> Option<String> {
        let w = self.whatsapp.as_ref()?;
        if mode == "subscribe" && w.verify_token == token {
            Some(challenge.to_string())
        } else {
            None
        }
    }

    /// Process an inbound webhook payload: extract messages, dedupe, generate
    /// a reply per message, and send it back. Returns a short summary.
    pub async fn handle_webhook(&self, state: &AppState, payload: &Value) -> String {
        let mut processed = 0;

        if let Some(entries) = payload.get("entry").and_then(|e| e.as_array()) {
            for entry in entries {
                let Some(changes) = entry.get("changes").and_then(|c| c.as_array()) else {
                    continue;
                };
                for change in changes {
                    // Only handle message events, not message-status events.
                    if change.get("field").and_then(|f| f.as_str()) != Some("messages") {
                        continue;
                    }
                    let Some(messages) = change
                        .get("value")
                        .and_then(|v| v.get("messages"))
                        .and_then(|m| m.as_array())
                    else {
                        continue;
                    };

                    for msg in messages {
                        let id = msg.get("id").and_then(|i| i.as_str()).unwrap_or("");
                        if id.is_empty() {
                            continue;
                        }
                        // Dedupe redelivered webhooks.
                        {
                            let mut seen = self.seen.lock().unwrap();
                            if !seen.insert(id.to_string()) {
                                continue;
                            }
                            if seen.len() > 2000 {
                                seen.clear();
                            }
                        }

                        let from = msg
                            .get("from")
                            .and_then(|f| f.as_str())
                            .unwrap_or("")
                            .to_string();
                        if from.is_empty() {
                            continue;
                        }
                        let msg_type = msg.get("type").and_then(|t| t.as_str()).unwrap_or("text");
                        let body = extract_body(msg, msg_type);

                        log::info!(
                            "[support-agent] inbound from {} ({}): {}",
                            from,
                            msg_type,
                            truncate(&body, 80)
                        );

                        let reply = self.generate_reply(state, &from, &body).await;

                        if self.enabled() {
                            match self.send_text(&from, &reply).await {
                                Ok(()) => {
                                    processed += 1;
                                    log::info!("[support-agent] replied to {}", from);
                                }
                                Err(e) => log::error!("[support-agent] send failed: {}", e),
                            }
                        }
                    }
                }
            }
        }

        if processed > 0 {
            format!("processed {} message(s)", processed)
        } else {
            "no inbound messages".to_string()
        }
    }

    const SYSTEM_PROMPT: &str = "You are Mosh, a customer support agent for a business, \
        handling support over WhatsApp. Be helpful, concise, and friendly. Answer customer \
        questions, help resolve issues, and guide them clearly. Keep replies short and \
        natural, suitable for a chat message. Do not use markdown formatting. If you do not \
        know something, say so honestly and offer to escalate to a human.";

    /// Generate a reply for a contact using the brain and conversation memory.
    pub async fn generate_reply(&self, state: &AppState, wa_id: &str, text: &str) -> String {
        // Snapshot recent history, then record the user turn.
        let recent: Vec<ChatMsg> = {
            let mut conv = self.conversations.lock().unwrap();
            let hist = conv.entry(wa_id.to_string()).or_default();
            let recent =
                hist.iter().skip(hist.len().saturating_sub(10)).cloned().collect::<Vec<_>>();
            hist.push(ChatMsg {
                role: "user".into(),
                content: text.to_string(),
            });
            if hist.len() > 20 {
                hist.drain(0..hist.len() - 20);
            }
            recent
        };

        let mut messages = vec![ChatMsg {
            role: "system".into(),
            content: Self::SYSTEM_PROMPT.to_string(),
        }];
        messages.extend(recent);
        messages.push(ChatMsg {
            role: "user".into(),
            content: text.to_string(),
        });

        match brain::complete_text(state, &messages).await {
            Ok(reply) => {
                let reply = sanitize_reply(&reply);
                {
                    let mut conv = self.conversations.lock().unwrap();
                    if let Some(hist) = conv.get_mut(wa_id) {
                        hist.push(ChatMsg {
                            role: "assistant".into(),
                            content: reply.clone(),
                        });
                    }
                }
                state.db.save("assistant", &reply).await;
                reply
            }
            Err(e) => {
                log::error!("[support-agent] brain failed: {}", e);
                "Sorry, I'm having trouble right now. Please try again in a moment.".to_string()
            }
        }
    }

    /// Send a text message to a contact through the WhatsApp Cloud API.
    pub async fn send_text(&self, to: &str, body: &str) -> Result<(), String> {
        let w = self.whatsapp.as_ref().ok_or("WhatsApp not configured")?;
        let client = reqwest::Client::new();
        let payload = json!({
            "messaging_product": "whatsapp",
            "recipient_type": "individual",
            "to": to,
            "type": "text",
            "text": { "body": body }
        });

        let resp = client
            .post(w.messages_url())
            .bearer_auth(&w.access_token)
            .json(&payload)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            Err(format!(
                "{} {}: {}",
                status.as_u16(),
                status.canonical_reason().unwrap_or(""),
                truncate(&text, 200)
            ))
        }
    }
}

/// A recorded research query, kept for short-term context.
#[derive(Clone)]
pub struct ResearchQuery {
    pub topic: String,
    pub focus: String,
    pub depth: String,
    pub report: String,
}

/// The research agent. A self-contained workforce worker: it turns a topic or
/// question into a structured report using the Mosh brain. It keeps a short
/// history of recent queries so follow-up questions stay in context.
pub struct ResearchAgent {
    /// Recent research queries (most recent last, capped).
    pub history: Mutex<Vec<ResearchQuery>>,
}

impl ResearchAgent {
    pub fn new() -> Self {
        Self {
            history: Mutex::new(Vec::new()),
        }
    }

    /// The research agent is brain-powered — available whenever Groq keys are
    /// configured (no external channel credentials needed).
    pub fn enabled(&self) -> bool {
        true
    }

    const SYSTEM_PROMPT: &str = "You are Mosh, a research agent in an AI workforce. \
        Given a topic or question, produce a clear, well-organized research report. \
        Structure every report with these markdown sections, in order: \
        ## Summary — a short, direct answer in 2-4 sentences; \
        ## Key Findings — a numbered list of the most important points; \
        ## Analysis — a concise interpretation connecting the findings; \
        ## Recommended Next Steps — concrete, actionable suggestions. \
        Be accurate, neutral and grounded. If you are uncertain, say so explicitly rather \
        than guessing. Use markdown headings and lists; keep the prose tight and scannable.";

    /// Run a research query and return a structured report.
    pub async fn research(
        &self,
        state: &AppState,
        topic: &str,
        focus: &str,
        depth: &str,
    ) -> String {
        let depth = depth.trim().to_lowercase();
        let depth_instruction = match depth.as_str() {
            "brief" => {
                "Keep it concise: a short summary, 3-5 key findings, and brief next steps."
            }
            "deep" => {
                "Be thorough and detailed: expand each section, add more findings and a fuller analysis."
            }
            _ => "Provide a balanced report: a solid summary, a clear set of findings, and practical next steps.",
        };

        // Snapshot recent research history for context.
        let recent: Vec<ResearchQuery> = {
            let hist = self.history.lock().unwrap();
            hist.iter().skip(hist.len().saturating_sub(5)).cloned().collect()
        };

        let mut messages = vec![ChatMsg {
            role: "system".into(),
            content: Self::SYSTEM_PROMPT.to_string(),
        }];

        // Give the model context about what was researched recently.
        if !recent.is_empty() {
            let mut ctx = String::from("Recent research queries you have handled:\n");
            for r in &recent {
                ctx.push_str(&format!("- \"{}\" (focus: {})\n", r.topic, r.focus));
            }
            ctx.push_str("Keep the new report consistent with this context where relevant.");
            messages.push(ChatMsg {
                role: "system".into(),
                content: ctx,
            });
        }

        let user_prompt = if focus.trim().is_empty() {
            format!(
                "Topic: {}\n\nProduce a {} research report for this topic.",
                topic, depth
            )
        } else {
            format!(
                "Topic: {}\nFocus: {}\n\nProduce a {} research report for this topic, paying special attention to the stated focus.",
                topic, focus, depth
            )
        };
        // Append the depth instruction as a final system note.
        messages.push(ChatMsg {
            role: "system".into(),
            content: depth_instruction.to_string(),
        });
        messages.push(ChatMsg {
            role: "user".into(),
            content: user_prompt,
        });

        match brain::complete_text(state, &messages).await {
            Ok(report) => {
                let report = report.trim().to_string();
                // Record the query for future context.
                {
                    let mut hist = self.history.lock().unwrap();
                    hist.push(ResearchQuery {
                        topic: topic.to_string(),
                        focus: focus.to_string(),
                        depth: depth.clone(),
                        report: report.clone(),
                    });
                    if hist.len() > 50 {
                        hist.drain(0..hist.len() - 50);
                    }
                }
                state.db.save("research", &report).await;
                report
            }
            Err(e) => {
                log::error!("[research-agent] brain failed: {}", e);
                "I couldn't complete that research request right now. Please try again in a moment."
                    .to_string()
            }
        }
    }

    /// Number of research queries handled (for status).
    pub fn queries(&self) -> usize {
        self.history.lock().unwrap().len()
    }
}

/// Extract a readable body from a WhatsApp message of any type.
fn extract_body(msg: &Value, msg_type: &str) -> String {
    match msg_type {
        "text" => msg
            .get("text")
            .and_then(|t| t.get("body"))
            .and_then(|b| b.as_str())
            .unwrap_or("")
            .to_string(),
        "image" => {
            let caption = msg
                .get("image")
                .and_then(|i| i.get("caption"))
                .and_then(|c| c.as_str())
                .unwrap_or("");
            if caption.is_empty() {
                "[image]".to_string()
            } else {
                caption.to_string()
            }
        }
        "voice" => "[voice message]".to_string(),
        "document" => "[document]".to_string(),
        "location" => "[location]".to_string(),
        "sticker" => "[sticker]".to_string(),
        "product" => "[product]".to_string(),
        other => format!("[{}]", other),
    }
}

/// Light cleanup for a reply: trim, strip markdown, collapse whitespace, cap
/// length (WhatsApp text messages have practical limits).
fn sanitize_reply(s: &str) -> String {
    let mut r = s.trim().to_string();
    r = r.replace("**", "").replace("__", "");
    // collapse runs of spaces and multiple blank lines
    let mut out = String::with_capacity(r.len());
    let mut prev_nl = false;
    for ch in r.chars() {
        if ch == '\n' {
            if !prev_nl {
                out.push(ch);
            }
            prev_nl = true;
        } else {
            if ch == ' ' && out.ends_with(' ') {
                continue;
            }
            out.push(ch);
            prev_nl = false;
        }
    }
    let out = out.trim().to_string();
    if out.chars().count() > 4096 {
        let mut t: String = out.chars().take(4096).collect();
        t.push('…');
        t
    } else {
        out
    }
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
