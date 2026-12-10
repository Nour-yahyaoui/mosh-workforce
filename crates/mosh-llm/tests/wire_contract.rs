//! The wire format against fixtures taken from what providers actually send.
//!
//! These are the shapes that break an agent loop: an assistant turn that is only calls, arguments
//! as an object, two calls in one turn, and a refusal. Each fixture is a real response body shape,
//! trimmed to the fields that matter.

use mosh_llm::{decode_calls, decode_finish_reason, decode_text, Message, ToolCall};
use serde_json::json;

#[test]
fn a_reply_that_is_only_a_call_has_no_text_and_one_call() {
    let body = json!({
        "id": "chatcmpl-1",
        "model": "openai/gpt-oss-120b",
        "choices": [{
            "index": 0,
            "message": {
                "role": "assistant",
                "content": null,
                "tool_calls": [{
                    "id": "call_abc",
                    "type": "function",
                    "function": { "name": "list_dir", "arguments": "{\"path\":\"src\"}" }
                }]
            },
            "finish_reason": "tool_calls"
        }]
    });
    assert_eq!(decode_text(&body).as_deref(), Some(""));
    let calls = decode_calls(&body["choices"][0]["message"]);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].name, "list_dir");
    assert_eq!(calls[0].parsed_arguments().expect("parse")["path"], "src");
    assert_eq!(decode_finish_reason(&body).as_deref(), Some("tool_calls"));
}

#[test]
fn a_reply_that_answers_and_calls_keeps_both() {
    let body = json!({ "choices": [{ "message": {
        "content": "Let me look at the project first.",
        "tool_calls": [{ "id": "c1", "function": { "name": "search",
            "arguments": "{\"query\":\"fn main\"}" } }]
    }}]});
    assert_eq!(
        decode_text(&body).as_deref(),
        Some("Let me look at the project first.")
    );
    assert_eq!(decode_calls(&body["choices"][0]["message"]).len(), 1);
}

/// The transcript a loop builds must be encodable back into a request: that round trip is where a
/// dropped `tool_call_id` turns into a 400 on the next turn.
#[test]
fn a_loop_transcript_survives_a_round_trip_through_the_wire() {
    let reply = json!({ "choices": [{ "message": {
        "content": "",
        "tool_calls": [
            { "id": "c1", "function": { "name": "read_file", "arguments": "{\"path\":\"a.rs\"}" } },
            { "id": "c2", "function": { "name": "read_file", "arguments": "{\"path\":\"b.rs\"}" } }
        ]
    }}]});
    let calls = decode_calls(&reply["choices"][0]["message"]);
    let mut transcript = vec![Message::system("you are mosh"), Message::user("read both")];
    transcript.push(Message::Assistant { content: String::new(), tool_calls: calls.clone() });
    for call in &calls {
        transcript.push(Message::tool_result(&call.id, format!("{} contents", call.name)));
    }
    let encoded: Vec<serde_json::Value> =
        transcript.iter().map(mosh_llm::encode_message).collect();
    assert_eq!(encoded[2]["tool_calls"].as_array().map(|a| a.len()), Some(2));
    assert_eq!(encoded[3]["role"], "tool");
    assert_eq!(encoded[3]["tool_call_id"], "c1");
    assert_eq!(encoded[4]["tool_call_id"], "c2");

    let decoded: Vec<Message> =
        serde_json::from_value(serde_json::Value::Array(encoded)).expect("decode");
    assert_eq!(decoded, transcript, "a transcript must be its own round trip");
}

#[test]
fn a_refusal_is_a_reply_with_no_calls_and_a_reason() {
    let body = json!({ "choices": [{ "message": { "content": "I cannot help with that." },
        "finish_reason": "stop" }] });
    assert!(decode_calls(&body["choices"][0]["message"]).is_empty());
    assert_eq!(decode_finish_reason(&body).as_deref(), Some("stop"));
}

#[test]
fn calls_keep_their_order_and_ids() {
    let message = json!({ "tool_calls": [
        { "id": "first", "function": { "name": "a", "arguments": "{}" } },
        { "id": "second", "function": { "name": "b", "arguments": "{}" } },
        { "id": "third", "function": { "name": "c", "arguments": "{}" } }
    ]});
    let calls = decode_calls(&message);
    let ids: Vec<&str> = calls.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, vec!["first", "second", "third"]);
    assert_eq!(calls[2], ToolCall::new("third", "c", "{}"));
}
