//! Rolling summaries: what a long run keeps when it can no longer keep everything.
//!
//! The problem is arithmetic. A model has a context window, a tool-heavy run produces file
//! contents, and the tenth file read does not fit. Dropping the oldest turns is the obvious fix
//! and the wrong one: the first turn is the task, and a run that forgets its own task starts
//! answering a different one.
//!
//! So this keeps the ends and compresses the middle. Two decisions make it predictable:
//!
//! 1. **The rules are deterministic, not a model call.** Asking a model to summarise its own
//!    transcript costs a request, can fail, and can hallucinate the task. A transcript edited by a
//!    rule can be tested exactly, and when it is wrong the wrongness is visible in a fixture.
//! 2. **What was dropped is stated in words that stay in the transcript.** The model is told a
//!    middle was compressed and which calls it covered, so it can re-read a file it needs rather
//!    than pretending it remembers one it never saw.

use mosh_llm::Message;

/// How much of the transcript is kept verbatim: this many leading turns (the task and the system
/// prompt) and this many trailing turns (the work in progress).
pub const KEEP_HEAD: usize = 2;
pub const KEEP_TAIL: usize = 6;

/// A transcript that fits a character budget, and what it cost to make it fit.
#[derive(Debug, Clone, PartialEq)]
pub struct Compacted {
    pub messages: Vec<Message>,
    /// Turns replaced by the summary. Zero means the transcript already fit.
    pub dropped: usize,
    /// The tool names the dropped turns called, so the note can name them.
    pub dropped_tools: Vec<String>,
}

impl Compacted {
    pub fn changed(&self) -> bool {
        self.dropped > 0
    }
}

/// The size of a transcript in characters, by the same measure the budget is set in.
pub fn size(messages: &[Message]) -> usize {
    messages
        .iter()
        .map(|message| message.text().chars().count() + 16)
        .sum()
}

/// Fit `messages` inside `budget` characters without losing the task or the newest work.
///
/// A transcript already inside the budget comes back untouched — a run that fits must not pay for
/// a summary it does not need. One that cannot be saved even by dropping everything between the
/// ends still gets the ends, because half a task is better than none.
pub fn compact(messages: Vec<Message>, budget: usize) -> Compacted {
    if size(&messages) <= budget || messages.len() <= KEEP_HEAD + KEEP_TAIL {
        let dropped = 0;
        return Compacted { messages, dropped, dropped_tools: Vec::new() };
    }
    let tail_start = messages.len() - KEEP_TAIL;
    let middle = &messages[KEEP_HEAD..tail_start];

    let mut dropped_tools: Vec<String> = Vec::new();
    for message in middle {
        if let Message::Assistant { tool_calls, .. } = message {
            for call in tool_calls {
                if !dropped_tools.contains(&call.name) {
                    dropped_tools.push(call.name.clone());
                }
            }
        }
    }

    let note = Message::user(summary_note(middle.len(), &dropped_tools));
    let mut out: Vec<Message> = messages[..KEEP_HEAD].to_vec();
    out.push(note);
    out.extend_from_slice(&messages[tail_start..]);
    Compacted { messages: out, dropped: middle.len(), dropped_tools }
}

/// What the model is told about the part of its own run it can no longer see. It names the tools
/// so the model knows whether anything it needs might be missing, and it says what to do about it.
fn summary_note(turns: usize, tools: &[String]) -> String {
    let what = if tools.is_empty() {
        "conversation".to_string()
    } else {
        format!("conversation, including calls to {}", tools.join(", "))
    };
    format!(
        "Earlier in this run {turns} turns of {what} were compressed to make room and are no \
         longer shown. If you need something you read earlier, read it again — do not assume you \
         still have it."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use mosh_llm::ToolCall;

    fn turn(text: &str) -> Message {
        Message::assistant(text)
    }

    fn transcript(turns: usize) -> Vec<Message> {
        let mut messages = vec![Message::system("you are mosh"), Message::user("read the project")];
        for index in 0..turns {
            messages.push(turn(&"x".repeat(40)));
            messages.push(Message::tool_result(format!("c{index}"), "y".repeat(40)));
        }
        messages
    }

    #[test]
    fn a_transcript_inside_the_budget_is_returned_untouched() {
        let messages = transcript(2);
        let compacted = compact(messages.clone(), 1_000_000);
        assert_eq!(compacted.messages, messages);
        assert!(!compacted.changed());
    }

    #[test]
    fn the_task_and_the_newest_turns_survive_compression() {
        let messages = transcript(10);
        let last = messages.last().cloned().expect("a last turn");
        let compacted = compact(messages, 200);

        assert!(compacted.changed());
        assert_eq!(compacted.messages[0].text(), "you are mosh");
        assert_eq!(compacted.messages[1].text(), "read the project");
        assert_eq!(compacted.messages.last(), Some(&last));
        assert!(compacted.messages.len() < 12);
    }

    #[test]
    fn what_was_dropped_is_stated_in_the_transcript_the_model_reads() {
        let mut messages = transcript(10);
        messages.insert(
            4,
            Message::Assistant {
                content: String::new(),
                tool_calls: vec![ToolCall::new("c9", "read_file", "{}")],
            },
        );
        let compacted = compact(messages, 100);
        let note = compacted
            .messages
            .iter()
            .find(|message| message.text().contains("compressed"))
            .expect("a note about the compression");
        assert!(note.text().contains("read_file"), "{}", note.text());
        assert!(note.text().contains("read it again"), "{}", note.text());
        assert_eq!(compacted.dropped_tools, vec!["read_file".to_string()]);
    }

    #[test]
    fn a_transcript_too_short_to_split_keeps_everything() {
        let messages = transcript(1);
        let compacted = compact(messages.clone(), 10);
        assert_eq!(compacted.messages, messages);
    }

    #[test]
    fn size_counts_every_turn_so_the_budget_is_not_optimistic() {
        let messages = vec![Message::user("hello"), Message::assistant("hi")];
        assert!(size(&messages) > 10);
        assert!(size(&messages) <= 200);
    }
}
