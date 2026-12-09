//! How the desk talks to the brain: whose grant a request spends, and what a failure says.
//!
//! Two decisions live here because `lib.rs` may not grow and both belong to this boundary.
//!
//! **Whose grant.** A local install is one person, so its grant stays tied to that install
//! even after cookies are cleared. A hosted desk is many people behind one process, so an
//! installation name there would hand the whole workspace one shared grant; those requests
//! are identified by the conversation instead, which is per browser.
//!
//! **What a failure says.** A refused heavy request is the one error the user can act on:
//! it carries when the grant comes back. "Brain returned HTTP 429" throws that away, so the
//! body is read and its `error` shown instead. Bounded and quiet on anything unexpected: a
//! diagnostic must never replace the real failure with its own.

use serde_json::Value;

/// Who a request's daily grant belongs to, as the two header values the brain reads.
///
/// Returns `(account, visitor)`. Exactly one of them carries identity: a named
/// installation cannot also be a shared desk, and a hosted visitor is not an installation.
pub fn owner_headers<'a>(hosted: bool, user: &'a str, chat_id: &'a str) -> (&'a str, &'a str) {
    if hosted {
        // No account: each browser gets its own grant. The chat id stands in for a
        // fingerprint because it is what the desk reliably has per conversation.
        ("", chat_id)
    } else {
        (user, chat_id)
    }
}

/// Attach the grant headers to an outgoing chat request.
pub fn with_owner(
    request: reqwest::RequestBuilder,
    hosted: bool,
    user: &str,
    chat_id: &str,
) -> reqwest::RequestBuilder {
    let (account, visitor) = owner_headers(hosted, user, chat_id);
    let request = request.header("x-mosh-visitor", visitor);
    if account.is_empty() { request } else { request.header("x-mosh-account", account) }
}

/// How much of an error body is worth reading. The real message is one sentence.
const MAX_BODY: usize = 4_096;

/// Forward one upstream error body and release the response, yielding the message inside.
///
/// Always returns text. A body that is not the expected JSON shape falls back to the plain
/// HTTP status, which is what the caller would have shown anyway.
pub async fn forward(mut response: reqwest::Response) -> String {
    let status = response.status();
    let retry_after = header(&response, "retry-after");
    let mut body = String::new();
    while body.len() < MAX_BODY {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                body.push_str(&String::from_utf8_lossy(&chunk[..chunk.len().min(MAX_BODY)]));
            }
            _ => break,
        }
    }

    let parsed = serde_json::from_str::<Value>(&body).ok();
    if let Some(message) = parsed
        .as_ref()
        .and_then(|value| value.get("error"))
        .and_then(Value::as_str)
        .filter(|message| !message.trim().is_empty())
    {
        return message.trim().to_string();
    }

    match retry_after {
        // No readable body, but the provider still said when to come back.
        Some(seconds) => format!(
            "The brain is rate limiting this workspace right now. Try again in about {seconds}s (HTTP {}).",
            status.as_u16()
        ),
        None => format!("Brain returned HTTP {}", status.as_u16()),
    }
}

fn header(response: &reqwest::Response, name: &str) -> Option<u64> {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.trim().parse::<u64>().ok())
}
