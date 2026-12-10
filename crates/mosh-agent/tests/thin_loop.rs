//! The loop against a scripted model: every way it can go, without a network.
//!
//! These tests are the ones that decide whether the loop is safe to point at a real model — each
//! asserts a property an agent loop is worthless without. A call and its result must stay paired; a
//! refusal must still be a turn; and a run that hits a ceiling must say so rather than stopping
//! quietly.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use mosh_agent::loop_runner::{Loop, Stopped, DEFAULT_MAX_ROUNDS};
use mosh_agent::observation::UNTRUSTED_NOTE;
use mosh_llm::message::ToolCall;
use mosh_llm::request::ReplyFuture;
use mosh_llm::{Message, Reply, Request, Transport};
use mosh_llm::TransportError;
use mosh_sandbox::Jail;
use mosh_store::{MemoryStore, Store};

/// A transport that replays replies and remembers every request, so a test can assert both what
/// the model was sent and what the loop did with what came back.
struct Scripted {
    replies: Mutex<Vec<Reply>>,
    seen: Mutex<Vec<Request>>,
}

impl Scripted {
    fn new(replies: Vec<Reply>) -> Arc<Scripted> {
        let seen = Mutex::new(Vec::new());
        Arc::new(Scripted { replies: Mutex::new(replies), seen })
    }

    fn requests(&self) -> Vec<Request> {
        self.seen.lock().expect("requests").clone()
    }
}

impl Transport for Scripted {
    fn send<'a>(&'a self, request: Request) -> ReplyFuture<'a> {
        Box::pin(async move {
            self.seen.lock().expect("seen").push(request);
            let mut replies = self.replies.lock().expect("replies");
            if replies.is_empty() {
                return Err(TransportError::Unavailable("the script ran out".into()));
            }
            Ok(replies.remove(0))
        })
    }
}

/// A project on disk with files worth reading, so a tool really runs.
fn project(files: &[(&str, &str)]) -> (PathBuf, Jail) {
    let root = std::env::temp_dir().join(format!(
        "mosh-agent-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default()
    ));
    std::fs::create_dir_all(&root).expect("temp root");
    for (name, body) in files {
        std::fs::write(root.join(name), body).expect("fixture file");
    }
    let jail = Jail::new(&root).expect("jail");
    (root, jail)
}

fn calls(call: Vec<ToolCall>) -> Reply {
    let finish_reason = Some("tool_calls".to_string());
    let text = String::new();
    Reply { text, calls: call, finish_reason, model: None }
}

fn answer(text: &str) -> Reply {
    Reply {
        text: text.to_string(),
        calls: Vec::new(),
        finish_reason: Some("stop".into()),
        model: None,
    }
}

fn call(id: &str, name: &str, arguments: &str) -> ToolCall {
    ToolCall::new(id, name, arguments)
}

fn tool_contents(messages: &[Message]) -> Vec<(String, String)> {
    messages
        .iter()
        .filter_map(|message| match message {
            Message::Tool { call_id, content } => Some((call_id.clone(), content.clone())),
            _ => None,
        })
        .collect()
}

fn start() -> Vec<Message> {
    vec![Message::system("you are mosh"), Message::user("what is in this project?")]
}

#[tokio::test]
async fn a_model_that_answers_without_calling_anything_costs_one_round() {
    let (root, jail) = project(&[]);
    let transport = Scripted::new(vec![answer("This project is empty.")]);
    let outcome = Loop::new(transport, jail, "probe-model").run(start()).await;

    assert_eq!(outcome.stopped, Stopped::Answered);
    assert_eq!(outcome.answer, "This project is empty.");
    assert_eq!(outcome.rounds, 1);
    assert_eq!(outcome.tool_calls, 0);
    assert_eq!(outcome.compactions, 0);
    assert!(outcome.answered());
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn a_call_a_result_and_a_second_turn_keep_their_ids_straight() {
    let (root, jail) = project(&[("notes.txt", "the answer is 42")]);
    let transport = Scripted::new(vec![
        calls(vec![call("c1", "read_file", r#"{"path":"notes.txt"}"#)]),
        answer("The file says the answer is 42."),
    ]);
    let outcome = Loop::new(transport.clone(), jail, "probe-model").run(start()).await;

    assert_eq!(outcome.stopped, Stopped::Answered);
    assert_eq!(outcome.rounds, 2);
    assert_eq!(outcome.tool_calls, 1);

    let results = tool_contents(&outcome.messages);
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0, "c1", "the result must answer the call by its id");
    assert!(results[0].1.contains("the answer is 42"));
    assert!(results[0].1.contains(UNTRUSTED_NOTE), "file content is data, and must say so");

    // The second request must contain the assistant turn *and* its result, in that order: a
    // provider rejects a tool message that follows nothing.
    let second = &transport.requests()[1];
    let roles: Vec<&str> = second
        .messages
        .iter()
        .map(|message| match message {
            Message::System { .. } => "system",
            Message::User { .. } => "user",
            Message::Assistant { .. } => "assistant",
            Message::Tool { .. } => "tool",
        })
        .collect();
    assert_eq!(roles, vec!["system", "user", "assistant", "tool"]);
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn every_request_is_offered_the_three_read_only_tools_and_nothing_else() {
    let (root, jail) = project(&[]);
    let transport = Scripted::new(vec![answer("done")]);
    Loop::new(transport.clone(), jail, "probe-model").run(start()).await;

    let body = transport.requests()[0].body();
    let names: Vec<&str> = body["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool["function"]["name"].as_str().expect("name"))
        .collect();
    assert_eq!(names, vec!["list_dir", "read_file", "search"]);
    assert_eq!(body["tool_choice"], "auto");
    assert_eq!(body["stream"], false);
    for forbidden in ["write_file", "run_shell", "delete"] {
        assert!(!names.contains(&forbidden), "{forbidden} must not be reachable yet");
    }
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn two_calls_in_one_turn_both_run_and_both_get_their_own_result() {
    let (root, jail) = project(&[("a.rs", "alpha"), ("b.rs", "beta")]);
    let transport = Scripted::new(vec![
        calls(vec![
            call("first", "read_file", r#"{"path":"a.rs"}"#),
            call("second", "read_file", r#"{"path":"b.rs"}"#),
        ]),
        answer("Both read."),
    ]);
    let outcome = Loop::new(transport, jail, "probe-model").run(start()).await;

    assert_eq!(outcome.tool_calls, 2);
    let results = tool_contents(&outcome.messages);
    let ids: Vec<&str> = results.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, vec!["first", "second"], "results keep the calls' order");
    assert!(results[0].1.contains("alpha") && results[1].1.contains("beta"));
    let _ = std::fs::remove_dir_all(root);
}

/// A model that invents a tool must get a refusal it can read — not a dead run, and not silence.
#[tokio::test]
async fn an_unknown_tool_is_a_refusal_the_model_can_act_on() {
    let (root, jail) = project(&[]);
    let transport = Scripted::new(vec![
        calls(vec![call("c1", "run_shell", r#"{"cmd":"rm -rf /"}"#)]),
        answer("I will not try that again."),
    ]);
    let outcome = Loop::new(transport, jail, "probe-model").run(start()).await;

    assert_eq!(outcome.stopped, Stopped::Answered);
    let results = tool_contents(&outcome.messages);
    assert_eq!(results.len(), 1);
    assert!(results[0].1.contains("\"ok\":false"), "{}", results[0].1);
    assert!(results[0].1.contains("run_shell"));
    for name in ["list_dir", "read_file", "search"] {
        assert!(results[0].1.contains(name), "the refusal lists {name}");
    }
    let _ = std::fs::remove_dir_all(root);
}

/// A path outside the jail is refused by the sandbox, and the refusal is still a turn.
#[tokio::test]
async fn a_path_that_escapes_the_jail_is_refused_without_ending_the_run() {
    let (root, jail) = project(&[]);
    let transport = Scripted::new(vec![
        calls(vec![call("c1", "read_file", r#"{"path":"../../etc/passwd"}"#)]),
        answer("That is outside the project."),
    ]);
    let outcome = Loop::new(transport, jail, "probe-model").run(start()).await;

    assert_eq!(outcome.stopped, Stopped::Answered);
    let results = tool_contents(&outcome.messages);
    assert!(results[0].1.contains("\"ok\":false"), "{}", results[0].1);
    assert!(!results[0].1.contains("root:"), "the jail must not have leaked a system file");
    let _ = std::fs::remove_dir_all(root);
}

/// The ceiling is the reason a looping model cannot run forever. It must be reported, not hidden.
#[tokio::test]
async fn a_model_that_only_ever_calls_tools_stops_at_the_ceiling_and_says_so() {
    let (root, jail) = project(&[]);
    let endless = (0..DEFAULT_MAX_ROUNDS)
        .map(|round| calls(vec![call(&format!("c{round}"), "list_dir", "{}")]))
        .collect();
    let transport = Scripted::new(endless);
    let outcome = Loop::new(transport.clone(), jail, "probe-model")
        .with_max_rounds(3)
        .run(start())
        .await;

    assert_eq!(outcome.stopped, Stopped::OutOfRounds);
    assert!(!outcome.answered());
    assert_eq!(outcome.rounds, 3);
    assert_eq!(outcome.tool_calls, 3);
    assert_eq!(outcome.answer, "");
    assert_eq!(transport.requests().len(), 3, "no fourth request after the ceiling");
    let _ = std::fs::remove_dir_all(root);
}

/// A provider failure ends the run with the history intact: what was done before the failure is
/// still on the record, which is what makes a failed run diagnosable.
#[tokio::test]
async fn a_transport_failure_keeps_the_work_already_done() {
    let (root, jail) = project(&[("x.txt", "contents")]);
    let transport = Scripted::new(vec![calls(vec![call(
        "c1",
        "read_file",
        r#"{"path":"x.txt"}"#,
    )])]);
    let outcome = Loop::new(transport, jail, "probe-model").run(start()).await;

    match &outcome.stopped {
        Stopped::Transport(detail) => assert!(detail.contains("unavailable"), "{detail}"),
        other => panic!("expected a transport failure, got {other:?}"),
    }
    assert_eq!(outcome.tool_calls, 1);
    assert_eq!(tool_contents(&outcome.messages).len(), 1, "the read that worked is kept");
    assert_eq!(outcome.answer, "");
    let _ = std::fs::remove_dir_all(root);
}

/// A run longer than the context budget sends less, and says so in its own report. The transcript
/// the run keeps is *not* shortened: compaction changes what the model sees, not what happened.
#[tokio::test]
async fn a_run_that_exceeds_the_budget_sends_a_compressed_middle() {
    let (root, jail) = project(&[("big.txt", &"z".repeat(400))]);
    let transport = Scripted::new(vec![
        calls(vec![call("c1", "read_file", r#"{"path":"big.txt"}"#)]),
        calls(vec![call("c2", "read_file", r#"{"path":"big.txt"}"#)]),
        calls(vec![call("c3", "read_file", r#"{"path":"big.txt"}"#)]),
        calls(vec![call("c4", "read_file", r#"{"path":"big.txt"}"#)]),
        answer("done"),
    ]);
    let outcome = Loop::new(transport.clone(), jail, "probe-model")
        .with_context_budget(600)
        .run(start())
        .await;

    assert_eq!(outcome.stopped, Stopped::Answered);
    assert!(outcome.compactions > 0, "the budget was exceeded, so a summary was due");
    let last = transport.requests().last().cloned().expect("a request");
    let note = last
        .messages
        .iter()
        .find(|message| message.text().contains("compressed"))
        .expect("the model is told its middle was compressed");
    assert!(note.text().contains("read it again"), "{}", note.text());
    // The run's own record still has every tool result.
    assert_eq!(tool_contents(&outcome.messages).len(), 4);
    let _ = std::fs::remove_dir_all(root);
}

/// Given a store, the loop records the run. Without one it records nothing and still works.
#[tokio::test]
async fn a_stored_run_can_be_read_back_turn_by_turn() {
    let (root, jail) = project(&[("f.txt", "hello")]);
    let transport = Scripted::new(vec![
        calls(vec![call("c1", "read_file", r#"{"path":"f.txt"}"#)]),
        answer("read it"),
    ]);
    let store = Arc::new(MemoryStore::new());
    let outcome = Loop::new(transport, jail, "probe-model")
        .with_store(store.clone(), "run-42")
        .run(start())
        .await;

    assert_eq!(outcome.stopped, Stopped::Answered);
    let turns = store.turns("run-42").expect("turns");
    // system+user are the caller's, then the assistant turn, the tool result, the final answer.
    assert_eq!(turns.len(), 3, "one turn per reply and per call");
    assert!(turns[0].contains("read_file"));
    assert!(turns[1].contains("hello"));
    assert!(turns[2].contains("read it"));
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn an_unstored_run_records_nothing_and_still_answers() {
    let (root, jail) = project(&[]);
    let transport = Scripted::new(vec![answer("nothing to do")]);
    let outcome = Loop::new(transport, jail, "probe-model").run(start()).await;
    assert_eq!(outcome.stopped, Stopped::Answered);
    let _ = std::fs::remove_dir_all(root);
}
