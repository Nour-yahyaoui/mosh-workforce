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
//! The full Mosh workforce is the [`WORKFORCE`] roster — a set of
//! brain-powered agents (coder, QA, analyst, writer, summarizer, translator,
//! explainer, operator, security, docs). Each is described by an [`AgentDef`]
//! and invoked uniformly via [`workforce_respond`] over `POST /api/agents/{id}`.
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
use crate::lock::lock;
use crate::agent_handshake::subscribe;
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
        subscribe(mode, token, &w.verify_token, challenge)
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
                            let mut seen = lock(&self.seen, "seen");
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
            let mut conv = lock(&self.conversations, "conversations");
            let hist = conv.entry(wa_id.to_string()).or_default();
            let recent =
                hist.iter().skip(hist.len().saturating_sub(10)).cloned().collect::<Vec<_>>();
            hist.push(ChatMsg {
                role: "user".into(),
                content: text.to_string(),
            });
            if hist.len() > 20 {
                let drop = hist.len() - 20;
                hist.drain(0..drop);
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
                    let mut conv = lock(&self.conversations, "conversations");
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
            let hist = lock(&self.history, "history");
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
                ctx.push_str(&format!(
                    "- \"{}\" (focus: {}, depth: {}): {}\n",
                    r.topic,
                    r.focus,
                    r.depth,
                    truncate(&r.report, 80)
                ));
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
                    let mut hist = lock(&self.history, "history");
                    hist.push(ResearchQuery {
                        topic: topic.to_string(),
                        focus: focus.to_string(),
                        depth: depth.clone(),
                        report: report.clone(),
                    });
                    if hist.len() > 50 {
                        let drop = hist.len() - 50;
                        hist.drain(0..drop);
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
        lock(&self.history, "history").len()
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

// ---------------------------------------------------------------------------
// Mosh Workforce — brain-powered agent roster
// ---------------------------------------------------------------------------
//
// A growing roster of specialized agents that all run on the Mosh brain. Each
// has a distinct responsibility and system prompt. They are invoked over the
// API with `POST /api/agents/{id}` and a JSON body `{ "input": "…", "context"? }`.
// The Customer Support (WhatsApp) and Research agents keep their dedicated
// endpoints; the agents below are the general workforce.

/// A brain-powered workforce agent definition.
pub struct AgentDef {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub description: &'static str,
    pub system_prompt: &'static str,
}

/// Which provider tier an agent's work belongs on.
///
/// Derived from the agent, not from the text of the request. The agents that produce a
/// deliverable — a page, a schema, a diff — are heavy work and belong on the coding tier; the
/// ones that talk about it, plan it or review it do not. A keyword test on the message would send
/// "explain this code to me" to the expensive tier, and "encode this string" with it, which is
/// why the answer lives here where it can be read and argued with.
pub fn tier_for(agent_id: &str) -> crate::provider::Role {
    match agent_id {
        // Writers of a deliverable: these are the calls whose quality shows on screen.
        "ui_builder" | "coder" | "neon_db" | "analyst" => crate::provider::Role::Coding,
        // Everyone else explains, reviews, plans or classifies. Their output is words about work
        // someone else did, and the cheap tier is the right tier for that.
        _ => crate::provider::Role::Thinking,
    }
}

/// The Mosh workforce roster (brain-powered agents).
///
/// Prompt text lives in `roster_prompts.rs`: this file carries the routing, the handshake and
/// the orchestration, and it is under a line ceiling that prompt edits have no business paying
/// for.
pub const WORKFORCE: &[AgentDef] = crate::roster_prompts::WORKFORCE;

/// Look up a workforce agent by id.
pub fn workforce_get(id: &str) -> Option<&'static AgentDef> {
    WORKFORCE.iter().find(|a| a.id == id)
}

/// Run a brain-powered workforce agent on an input, returning its reply.
pub async fn workforce_respond(
    state: &AppState,
    agent_id: &str,
    input: &str,
    context: &str,
) -> Result<String, String> {
    let def = workforce_get(agent_id).ok_or_else(|| format!("unknown agent: {agent_id}"))?;

    // The agent's own prompt, then today's date. A subagent builds the page too, and a page's
    // footer is where a model without a clock writes last year — see `prompts::system_prompt_on`.
    let mut messages = vec![ChatMsg {
        role: "system".into(),
        content: format!("{}\n\n{}", def.system_prompt, crate::prompts::date_line()),
    }];
    if !context.trim().is_empty() {
        messages.push(ChatMsg { role: "system".into(), content: format!("Context:\n{}", context) });
    }
    messages.push(ChatMsg { role: "user".into(), content: input.to_string() });

    brain::complete_text_as(state, tier_for(agent_id), &messages).await
}

/// Serialise a workforce agent for the API listing.
pub fn agent_def_json(a: &AgentDef) -> Value {
    json!({
        "id": a.id,
        "name": a.name,
        "role": a.role,
        "description": a.description,
        "brain_powered": true,
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    /// The routing this replaced sent every agent to the cheap tier, which is why a page builder
    /// was writing a landing page on the model kept for explaining things. The split is made from
    /// the agent's identity, so it can be asserted without a provider.
    #[test]
    fn agents_that_produce_a_deliverable_are_coding_tier() {
        for id in ["ui_builder", "coder", "neon_db", "analyst"] {
            assert_eq!(tier_for(id), crate::provider::Role::Coding, "{id}");
        }
    }

    /// Reviewers, planners, researchers and the support desk talk about work rather than do it.
    #[test]
    fn agents_that_talk_about_work_stay_on_the_cheap_tier() {
        for id in ["qa", "writer", "summarizer", "translator", "explainer", "not-an-agent"] {
            assert_eq!(tier_for(id), crate::provider::Role::Thinking, "{id}");
        }
    }
}
