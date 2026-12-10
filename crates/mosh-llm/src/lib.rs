//! mosh-llm — Model providers and routing.
//!
//! Owns the transcript a model is sent ([`Message`]), the OpenAI-compatible wire format
//! ([`wire`]), and [`complete`] — one request, one reply — behind a [`Transport`] so the
//! agent loop can be tested against a fixture instead of a network.
//!
//! Scope, deliberately: **non-streaming completions with tool calls.** That is the whole of what
//! the agent loop needs to be measurable, and measuring it first decides how the streaming version
//! should be built. A streamed call arrives as fragments that have to be assembled by index, and
//! writing that before knowing whether the model calls tools reliably would be building the hard
//! half of a feature whose easy half might not work.
//!
//! The rest of the system must never name a vendor: adding a provider is a new [`Transport`], not
//! a change in the agent loop.

pub mod message;
pub mod request;
pub mod wire;

pub use message::{Message, ToolCall};
pub use request::{Transport, TransportError};
pub use wire::{decode_calls, decode_finish_reason, decode_text, encode_message};

use std::sync::Arc;

use serde_json::Value;

/// One request to a model: the transcript, the tools it may call, and how it is sampled.
#[derive(Debug, Clone)]
pub struct Request {
    pub model: String,
    pub messages: Vec<Message>,
    /// The `tools` array from `mosh_tools::schema::catalogue()`. Empty means a plain completion,
    /// which is also how a model is asked to stop calling tools and answer.
    pub tools: Value,
    pub temperature: f32,
    pub max_tokens: u32,
}

impl Request {
    pub fn new(model: impl Into<String>, messages: Vec<Message>) -> Request {
        Request {
            model: model.into(),
            messages,
            tools: Value::Array(Vec::new()),
            temperature: 0.6,
            max_tokens: 4096,
        }
    }

    pub fn with_tools(mut self, tools: Value) -> Request {
        self.tools = tools;
        self
    }

    pub fn with_temperature(mut self, temperature: f32) -> Request {
        self.temperature = temperature;
        self
    }

    pub fn with_max_tokens(mut self, max_tokens: u32) -> Request {
        self.max_tokens = max_tokens;
        self
    }

    /// The request body, in the shape every OpenAI-compatible server reads.
    pub fn body(&self) -> Value {
        let mut body = serde_json::json!({
            "model": self.model,
            "messages": self.messages.iter().map(encode_message).collect::<Vec<_>>(),
            "temperature": self.temperature,
            "max_completion_tokens": self.max_tokens,
            "stream": false,
        });
        if let Some(tools) = self.tools.as_array() {
            if !tools.is_empty() {
                body["tools"] = self.tools.clone();
                // "auto" is the honest default: the model decides, and a loop that wants an
                // answer rather than a call sends no tools at all.
                body["tool_choice"] = Value::String("auto".into());
            }
        }
        body
    }

    /// True when the model is allowed to call a tool.
    pub fn offers_tools(&self) -> bool {
        self.tools.as_array().map(|tools| !tools.is_empty()).unwrap_or(false)
    }
}

/// What a model said: its words, the calls it asked for, and why it stopped.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub text: String,
    pub calls: Vec<ToolCall>,
    pub finish_reason: Option<String>,
    /// The model id the provider reports having served this, when it says. It can differ from the
    /// request's model — routers and failover both do that — so it is recorded, not assumed.
    pub model: Option<String>,
}

impl Reply {
    pub fn wants_tools(&self) -> bool {
        !self.calls.is_empty()
    }

    /// The reply as the transcript should remember it, so the next turn has its own words back.
    pub fn as_message(&self) -> Message {
        Message::Assistant { content: self.text.clone(), tool_calls: self.calls.clone() }
    }
}

/// One completion, end to end, against whatever transport the caller supplies.
///
/// Malformed tool arguments are **retried once** with a corrective message before failing: a model
/// that emits a trailing comma can usually fix it when it is shown the exact text it produced, and
/// a loop that gives up on the first `}` in the wrong place is a loop that fails on half its real
/// requests. The retry is bounded and typed — never a second guess at what the model meant.
pub async fn complete(
    transport: Arc<dyn Transport>,
    request: Request,
) -> Result<Reply, TransportError> {
    let first = transport.send(request.clone()).await?;
    if let Some(reply) = repaired_ok(&first) {
        return Ok(reply);
    }
    let correction = request
        .messages
        .iter()
        .cloned()
        .chain(std::iter::once(Message::user(correction_prompt(&first))))
        .collect();
    let second = transport
        .send(Request { messages: correction, ..request.clone() })
        .await?;
    repaired_ok(&second).ok_or_else(|| TransportError::MalformedArguments {
        tool: second.calls.first().map(|call| call.name.clone()).unwrap_or_default(),
        text: second.calls.first().map(|call| call.arguments.clone()).unwrap_or_default(),
    })
}

/// A reply whose calls all parse, or `None` when one of them did not.
fn repaired_ok(reply: &Reply) -> Option<Reply> {
    let all_parse = reply
        .calls
        .iter()
        .all(|call| call.parsed_arguments().is_ok());
    all_parse.then(|| reply.clone())
}

/// What a model is shown when its own arguments did not parse. It quotes the exact text back:
/// "malformed" alone gets the same malformed output again.
pub fn correction_prompt(reply: &Reply) -> String {
    let broken = reply
        .calls
        .first()
        .map(|call| call.arguments.clone())
        .unwrap_or_default();
    format!(
        "The arguments you sent for the tool were not valid JSON, so the call could not be made. \
         You sent: {broken}\nSend the same tool call again with the arguments as one valid JSON \
         object — no trailing commas, no comments, no text around it."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::ToolCall;
    use crate::request::ReplyFuture;
    use serde_json::json;
    use std::sync::Mutex;

    /// A transport that replays scripted replies and records what it was asked.
    struct Scripted {
        replies: Mutex<Vec<Reply>>,
        seen: Mutex<Vec<Request>>,
    }

    impl Scripted {
        fn new(replies: Vec<Reply>) -> Arc<Scripted> {
            Arc::new(Scripted { replies: Mutex::new(replies), seen: Mutex::new(Vec::new()) })
        }
    }

    impl Transport for Scripted {
        fn send<'a>(&'a self, request: Request) -> ReplyFuture<'a> {
            Box::pin(async move {
                self.seen.lock().unwrap().push(request);
                let mut replies = self.replies.lock().unwrap();
                if replies.is_empty() {
                    return Err(TransportError::Unavailable("script exhausted".into()));
                }
                Ok(replies.remove(0))
            })
        }
    }

    fn call(name: &str, arguments: &str) -> Reply {
        Reply {
            text: String::new(),
            calls: vec![ToolCall::new("c1", name, arguments)],
            finish_reason: Some("tool_calls".into()),
            model: Some("test-model".into()),
        }
    }

    #[tokio::test]
    async fn a_well_formed_call_comes_back_without_a_retry() {
        let transport = Scripted::new(vec![call("read_file", "{\"path\":\"a.rs\"}")]);
        let reply = complete(transport.clone(), Request::new("m", vec![Message::user("go")]))
            .await
            .expect("reply");
        assert!(reply.wants_tools());
        assert_eq!(transport.seen.lock().unwrap().len(), 1);
    }

    /// A trailing comma is the most common real failure, and the second attempt is allowed to fix
    /// it. The correction has to quote what the model actually sent or it repeats itself.
    #[tokio::test]
    async fn malformed_arguments_get_exactly_one_corrective_retry() {
        let transport = Scripted::new(vec![
            call("read_file", "{\"path\": \"a.rs\",}"),
            call("read_file", "{\"path\":\"a.rs\"}"),
        ]);
        let reply = complete(transport.clone(), Request::new("m", vec![Message::user("go")]))
            .await
            .expect("the retry fixed it");
        assert_eq!(reply.calls[0].arguments, "{\"path\":\"a.rs\"}");
        let seen = transport.seen.lock().unwrap();
        assert_eq!(seen.len(), 2);
        let correction = seen[1].messages.last().expect("a correction was appended");
        assert!(correction.text().contains("{\"path\": \"a.rs\",}"), "{}", correction.text());
    }

    #[tokio::test]
    async fn malformed_twice_is_a_typed_error_not_a_third_attempt() {
        let transport = Scripted::new(vec![
            call("read_file", "{oops"),
            call("read_file", "{oops again"),
        ]);
        let error = complete(transport.clone(), Request::new("m", vec![Message::user("go")]))
            .await
            .unwrap_err();
        match error {
            TransportError::MalformedArguments { tool, text } => {
                assert_eq!(tool, "read_file");
                assert_eq!(text, "{oops again");
            }
            other => panic!("wrong error: {other:?}"),
        }
        assert_eq!(transport.seen.lock().unwrap().len(), 2);
    }

    #[test]
    fn a_plain_answer_offers_no_tools_and_sends_no_tool_fields() {
        let request = Request::new("m", vec![Message::user("hi")]);
        assert!(!request.offers_tools());
        let body = request.body();
        assert!(body.get("tools").is_none());
        assert!(body.get("tool_choice").is_none());
        assert_eq!(body["stream"], false);
    }

    #[test]
    fn tools_are_sent_with_auto_choice_when_offered() {
        let tools = json!([{ "type": "function", "function": { "name": "read_file" } }]);
        let request = Request::new("m", vec![Message::user("hi")]).with_tools(tools.clone());
        assert!(request.offers_tools());
        let body = request.body();
        assert_eq!(body["tools"], tools);
        assert_eq!(body["tool_choice"], "auto");
    }

    #[test]
    fn a_reply_becomes_the_assistant_turn_it_came_from() {
        let reply = call("read_file", "{}");
        let message = reply.as_message();
        match message {
            Message::Assistant { tool_calls, .. } => assert_eq!(tool_calls, reply.calls),
            other => panic!("wrong message: {other:?}"),
        }
    }
}
