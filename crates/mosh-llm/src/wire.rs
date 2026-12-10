//! The OpenAI-compatible wire format: how a [`Message`] becomes JSON and a reply becomes a turn.
//!
//! Written against the shape Groq, Arena and most local servers share. Kept apart from the
//! transport so it can be tested on strings — every provider bug this file guards against
//! (a missing `content`, arguments serialised as an object instead of a string, an assistant
//! turn that asked for two tools) is visible in a fixture and invisible in a live call.
//!
//! **`arguments` is a JSON-encoded string on the wire**, not an object. A model that returns an
//! object is accepted by some servers and rejected by others; the parser here takes both and
//! normalises to the string, because the repair path needs the text.

use serde_json::{json, Value};

use crate::message::{Message, ToolCall};

/// One message in the provider's shape.
pub fn encode_message(message: &Message) -> Value {
    match message {
        Message::System { content } => json!({ "role": "system", "content": content }),
        Message::User { content } => json!({ "role": "user", "content": content }),
        Message::Assistant { content, tool_calls } => {
            let mut encoded = json!({ "role": "assistant", "content": content });
            if !tool_calls.is_empty() {
                encoded["tool_calls"] = Value::Array(tool_calls.iter().map(encode_call).collect());
            }
            encoded
        }
        Message::Tool { call_id, content } => {
            json!({ "role": "tool", "tool_call_id": call_id, "content": content })
        }
    }
}

fn encode_call(call: &ToolCall) -> Value {
    json!({
        "id": call.id,
        "type": "function",
        "function": { "name": call.name, "arguments": call.arguments },
    })
}

/// The tool calls in one assistant message of a reply, whether it is the response body or a
/// streamed delta. Returns an empty list when the model simply answered.
///
/// A delta fragment (a streamed call split across chunks) is *not* handled here: assembling one
/// is the streaming reader's job, and doing it in the same function that parses a complete
/// message would be the place both bugs live.
pub fn decode_calls(message: &Value) -> Vec<ToolCall> {
    let Some(calls) = message.get("tool_calls").and_then(Value::as_array) else {
        return Vec::new();
    };
    calls.iter().filter_map(decode_call).collect()
}

fn decode_call(call: &Value) -> Option<ToolCall> {
    let id = call.get("id").and_then(Value::as_str)?.to_string();
    let function = call.get("function")?;
    let name = function.get("name").and_then(Value::as_str)?.to_string();
    // `arguments` is normally a string of JSON; a few servers send the object itself. Both are
    // kept as text so the call site has one thing to parse and one thing to repair.
    let arguments = match function.get("arguments") {
        Some(Value::String(text)) => text.clone(),
        Some(value @ Value::Object(_)) => value.to_string(),
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    };
    Some(ToolCall { id, name, arguments })
}

/// The text of a reply's first choice, or an empty string when the model answered with only a
/// call. `None` means the body had no choices at all, which is a provider fault, not an answer.
pub fn decode_text(body: &Value) -> Option<String> {
    let message = body.pointer("/choices/0/message")?;
    Some(match message.get("content") {
        Some(Value::String(text)) => text.clone(),
        // A model that emitted only tool calls often sends `null` here.
        Some(Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    })
}

/// Why the model stopped, if it said. `tool_calls` is the one that matters to a loop.
pub fn decode_finish_reason(body: &Value) -> Option<String> {
    body.pointer("/choices/0/finish_reason")
        .and_then(Value::as_str)
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_turn_encodes_to_the_provider_shape() {
        assert_eq!(
            encode_message(&Message::user("hi")),
            json!({ "role": "user", "content": "hi" })
        );
        assert_eq!(
            encode_message(&Message::tool_result("call-1", "file contents")),
            json!({ "role": "tool", "tool_call_id": "call-1", "content": "file contents" })
        );
    }

    /// The arguments go on the wire as a *string*. Sending an object is what makes one provider
    /// accept a call and the next reject it.
    #[test]
    fn a_call_argument_is_a_json_encoded_string_on_the_wire() {
        let turn = Message::Assistant {
            content: "reading it now".into(),
            tool_calls: vec![ToolCall::new("c1", "read_file", "{\"path\":\"a.rs\"}")],
        };
        let encoded = encode_message(&turn);
        assert_eq!(encoded["tool_calls"][0]["function"]["name"], "read_file");
        assert_eq!(encoded["tool_calls"][0]["function"]["arguments"], "{\"path\":\"a.rs\"}");
        assert!(encoded["tool_calls"][0]["function"]["arguments"].is_string());
    }

    #[test]
    fn two_calls_in_one_turn_both_survive() {
        let body = json!({ "choices": [{ "message": {
            "content": null,
            "tool_calls": [
                { "id": "a", "function": { "name": "list_dir", "arguments": "{\"path\":\"\"}" } },
                { "id": "b", "function": { "name": "search", "arguments": "{\"query\":\"x\"}" } }
            ]
        }}]});
        let calls = decode_calls(&body["choices"][0]["message"]);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].name, "list_dir");
        assert_eq!(calls[1].id, "b");
    }

    /// Some servers send the arguments as an object. Normalising to text keeps one parse path.
    #[test]
    fn object_arguments_are_normalised_to_text() {
        let message = json!({ "tool_calls": [
            { "id": "a", "function": { "name": "read_file", "arguments": { "path": "a.rs" } } }
        ]});
        let calls = decode_calls(&message);
        assert_eq!(calls[0].arguments, "{\"path\":\"a.rs\"}");
        assert_eq!(calls[0].parsed_arguments().expect("parse")["path"], "a.rs");
    }

    #[test]
    fn a_call_with_no_arguments_is_empty_not_missing() {
        let message = json!({ "tool_calls": [
            { "id": "a", "function": { "name": "list_dir", "arguments": null } }
        ]});
        let calls = decode_calls(&message);
        assert_eq!(calls[0].arguments, "");
        assert_eq!(calls[0].parsed_arguments().expect("parse"), json!({}));
    }

    #[test]
    fn an_answer_with_no_calls_is_empty() {
        assert!(decode_calls(&json!({ "content": "hello" })).is_empty());
        assert!(decode_calls(&json!({})).is_empty());
    }

    #[test]
    fn text_is_read_from_the_first_choice_and_null_content_is_empty() {
        let body = json!({ "choices": [{ "message": { "content": "the answer" } }] });
        assert_eq!(decode_text(&body).as_deref(), Some("the answer"));
        let tool_only = json!({ "choices": [{ "message": { "content": null } }] });
        assert_eq!(decode_text(&tool_only).as_deref(), Some(""));
        assert_eq!(decode_text(&json!({})), None, "no choices is a provider fault");
    }

    #[test]
    fn a_call_only_reply_reports_why_it_stopped() {
        let body = json!({ "choices": [{ "message": { "content": null },
            "finish_reason": "tool_calls" }] });
        assert_eq!(decode_finish_reason(&body).as_deref(), Some("tool_calls"));
        assert_eq!(decode_finish_reason(&json!({})), None);
    }

    /// A call with no id cannot be answered: the result has nothing to pair with, and a provider
    /// will reject the next request. Dropping it is better than sending an unusable turn.
    #[test]
    fn a_call_without_an_id_is_dropped() {
        let message = json!({ "tool_calls": [
            { "function": { "name": "read_file", "arguments": "{}" } },
            { "id": "b", "function": { "name": "search", "arguments": "{}" } }
        ]});
        let calls = decode_calls(&message);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "b");
    }
}
