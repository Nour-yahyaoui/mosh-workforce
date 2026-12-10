//! The transcript a model is sent, including the calls it asked for.
//!
//! One shape covers all four kinds of turn: a system prompt, a person, an assistant — which may
//! also carry the tool calls it requested — and a tool result. A provider adapter maps this onto
//! its own wire format; nothing outside this crate should have to know that OpenAI calls the
//! result a `role: "tool"` message with a `tool_call_id`.

use serde::{Deserialize, Serialize};

/// One conversation turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum Message {
    System {
        content: String,
    },
    User {
        content: String,
    },
    /// What the model said, and the calls it asked for in the same breath. Both are kept: a
    /// model that requested two tools and explained why needs its own words back, and a
    /// transcript that drops them makes the next turn's request look unmotivated.
    Assistant {
        content: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tool_calls: Vec<ToolCall>,
    },
    /// The result of one call. `call_id` is what pairs it with the request above.
    Tool {
        call_id: String,
        content: String,
    },
}

impl Message {
    pub fn system(content: impl Into<String>) -> Message {
        Message::System { content: content.into() }
    }

    pub fn user(content: impl Into<String>) -> Message {
        Message::User { content: content.into() }
    }

    pub fn assistant(content: impl Into<String>) -> Message {
        Message::Assistant { content: content.into(), tool_calls: Vec::new() }
    }

    pub fn tool_result(call_id: impl Into<String>, content: impl Into<String>) -> Message {
        Message::Tool { call_id: call_id.into(), content: content.into() }
    }

    /// The words in this turn, regardless of who said them. Used for budgets and for logging;
    /// never for a provider request, which needs the roles.
    pub fn text(&self) -> &str {
        match self {
            Message::System { content }
            | Message::User { content }
            | Message::Assistant { content, .. }
            | Message::Tool { content, .. } => content,
        }
    }
}

/// A call the model asked for: a tool name and the arguments it wants passed.
///
/// `arguments` stays a string exactly as the model sent it. Parsing is deliberate and happens at
/// the call site, because the malformed-JSON case has to be repairable — a model that emits a
/// trailing comma gets one corrective turn, and that is only possible if the raw text survived.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

impl ToolCall {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        arguments: impl Into<String>,
    ) -> Self {
        ToolCall {
            id: id.into(),
            name: name.into(),
            arguments: arguments.into(),
        }
    }

    /// The arguments as JSON, or an error naming what the model sent. A model that produced a
    /// truncated object or a trailing comma is the case this exists for.
    pub fn parsed_arguments(&self) -> Result<serde_json::Value, String> {
        if self.arguments.trim().is_empty() {
            // An empty argument list is legitimate: a tool with no parameters.
            return Ok(serde_json::json!({}));
        }
        serde_json::from_str(&self.arguments).map_err(|error| {
            format!("tool {} sent arguments that are not JSON ({error})", self.name)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_turn_round_trips_through_json() {
        let messages =
            vec![Message::system("you are mosh"), Message::user("hello"), Message::assistant("hi")];
        let encoded = serde_json::to_string(&messages).expect("encode");
        let decoded: Vec<Message> = serde_json::from_str(&encoded).expect("decode");
        assert_eq!(decoded, messages);
        assert!(encoded.contains("\"role\":\"user\""));
    }

    /// An assistant turn with no calls must not invent an empty `tool_calls` array: some
    /// providers reject the field outright, and all of them read it as "expects a result".
    #[test]
    fn an_assistant_turn_without_calls_omits_the_field() {
        let encoded = serde_json::to_string(&Message::assistant("done")).expect("encode");
        assert!(!encoded.contains("tool_calls"), "{encoded}");
    }

    #[test]
    fn a_call_round_trips_with_its_id_and_raw_arguments() {
        let call = ToolCall::new("call-1", "read_file", "{\"path\":\"src/main.rs\"}");
        let encoded = serde_json::to_string(&call).expect("encode");
        let decoded: ToolCall = serde_json::from_str(&encoded).expect("decode");
        assert_eq!(decoded, call);
        assert_eq!(decoded.parsed_arguments().expect("parse")["path"], "src/main.rs");
    }

    #[test]
    fn empty_arguments_are_a_call_with_no_parameters() {
        let call = ToolCall::new("c", "list_dir", "");
        assert_eq!(call.parsed_arguments().expect("parse"), serde_json::json!({}));
    }

    /// The repair path needs the raw text, so the error must name the model's own mistake rather
    /// than swallowing it into `{}`.
    #[test]
    fn malformed_arguments_are_an_error_that_names_the_tool() {
        let call = ToolCall::new("c", "read_file", "{\"path\": \"src/main.rs\",}");
        let error = call.parsed_arguments().unwrap_err();
        assert!(error.contains("read_file"), "{error}");
        assert!(error.contains("not JSON"), "{error}");
    }
}
