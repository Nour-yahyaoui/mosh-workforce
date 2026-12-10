//! The loop: ask, call what it asked for, observe, ask again.
//!
//! Deliberately the smallest thing that can be measured. It reads, and only reads: `mosh-tools`
//! implements three read-only tools and this crate adds no policy of its own, because approval
//! belongs to writing and running, neither of which exists yet.
//!
//! **The loop is bounded by turns, not by hope.** A model that calls a tool forever must be cut
//! off by something that is not a timeout, and the reason must survive into a returned outcome —
//! a loop that stops without saying why is a loop whose failure cannot be diagnosed.
//!
//! **Every call gets a result under its own id, even when it did not run.** That is what keeps the
//! transcript legal for the next request: a call with no matching result is a 400, so a refusal is
//! still a turn.

use std::sync::Arc;

use mosh_llm::{complete, Message, Request, ToolCall, Transport};
use mosh_sandbox::Jail;
use mosh_store::Store;
use mosh_tools::{schema, ToolOutput};
use mosh_types::MoshError;

use crate::observation::observe;
use crate::summary::{compact, Compacted};

/// What one run produced, and whether it finished.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// The transcript including every tool result — what the run actually did.
    pub messages: Vec<Message>,
    /// The model's last words. Empty when the run was cut off before it answered.
    pub answer: String,
    /// Why the run ended. `Answered` is the only one that is a success.
    pub stopped: Stopped,
    /// Calls actually executed. The retry inside `complete` is not counted, so this is the number
    /// a reliability measurement wants.
    pub tool_calls: usize,
    /// Turns spent. A run that answered immediately spends one.
    pub rounds: usize,
    /// How many rounds had their middle compressed to fit the context budget.
    pub compactions: usize,
}

/// Why a run ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Stopped {
    /// The model answered without asking for a tool. The only clean ending.
    Answered,
    /// Every round asked for tools and the budget ran out first.
    OutOfRounds,
    /// The provider failed. The calls already made are in `messages`.
    Transport(String),
}

impl Outcome {
    pub fn answered(&self) -> bool {
        self.stopped == Stopped::Answered
    }
}

/// Enough rounds to read around a project three or four times; low enough that a model looping on
/// `list_dir` stops in seconds rather than at the provider's request timeout.
pub const DEFAULT_MAX_ROUNDS: usize = 8;

/// How many characters of transcript are sent before the middle is compressed. Sized for a
/// 128k-token context with room left for the reply: a run that hits this is already large, so the
/// number is a ceiling on cost, not a target.
pub const DEFAULT_CONTEXT_BUDGET: usize = 240_000;

/// A loop with a model, a project, and a ceiling on how many times it may ask.
pub struct Loop {
    transport: Arc<dyn Transport>,
    jail: Jail,
    model: String,
    max_rounds: usize,
    context_budget: usize,
    store: Option<Arc<dyn Store>>,
    run_id: Option<String>,
}

impl Loop {
    pub fn new(transport: Arc<dyn Transport>, jail: Jail, model: impl Into<String>) -> Loop {
        let max_rounds = DEFAULT_MAX_ROUNDS;
        Loop {
            transport,
            jail,
            model: model.into(),
            max_rounds,
            context_budget: DEFAULT_CONTEXT_BUDGET,
            store: None,
            run_id: None,
        }
    }

    pub fn with_max_rounds(mut self, max_rounds: usize) -> Loop {
        self.max_rounds = max_rounds.max(1);
        self
    }

    pub fn with_context_budget(mut self, characters: usize) -> Loop {
        self.context_budget = characters;
        self
    }

    /// Record every turn under `run_id`. Without this the loop keeps nothing, which is the right
    /// default for a probe and the wrong one for a run a person is watching.
    pub fn with_store(mut self, store: Arc<dyn Store>, run_id: impl Into<String>) -> Loop {
        self.store = Some(store);
        self.run_id = Some(run_id.into());
        self
    }

    /// Run from a starting transcript — normally a system prompt and one request.
    pub async fn run(self, mut messages: Vec<Message>) -> Outcome {
        let mut tool_calls = 0;
        let mut compactions = 0;
        let tools = schema::catalogue();
        for round in 0..self.max_rounds {
            // The transcript is compressed only when it actually exceeds the budget, so a short
            // run never pays for a summary. The full transcript is kept in `messages` either way:
            // compaction decides what the model *sees*, not what the run did.
            let seen = self.fit(messages.clone(), &mut compactions);
            // Tools are offered on every round including the last: a model that wanted to answer
            // would have answered, and hiding them on the final turn only produces a guess.
            let request = Request::new(&self.model, seen).with_tools(tools.clone());
            let reply = match complete(self.transport.clone(), request).await {
                Ok(reply) => reply,
                Err(error) => {
                    let answer = String::new();
                    let stopped = Stopped::Transport(error.to_string());
                    let rounds = round + 1;
                    return Outcome { messages, answer, stopped, tool_calls, rounds, compactions };
                }
            };

            let spoken = reply.as_message();
            self.record(&spoken);
            messages.push(spoken);
            if !reply.wants_tools() {
                let answer = reply.text;
                let stopped = Stopped::Answered;
                return Outcome {
                    messages,
                    answer,
                    stopped,
                    tool_calls,
                    rounds: round + 1,
                    compactions,
                };
            }
            for call in &reply.calls {
                let result = self.execute(call);
                self.record(&result);
                messages.push(result);
                tool_calls += 1;
            }
        }
        Outcome {
            messages,
            answer: String::new(),
            stopped: Stopped::OutOfRounds,
            tool_calls,
            rounds: self.max_rounds,
            compactions,
        }
    }

    /// What the model is shown this round: the whole transcript, or the ends of it when the budget
    /// is exceeded. Compaction is counted so a run's report can say whether it happened.
    fn fit(&self, messages: Vec<Message>, compactions: &mut usize) -> Vec<Message> {
        let Compacted { messages, dropped, .. } = compact(messages, self.context_budget);
        if dropped > 0 {
            *compactions += 1;
        }
        messages
    }

    /// Persist one turn when there is somewhere to persist it. A store failure must not kill a
    /// run the person is watching: the transcript in memory is the run, the store is its record.
    fn record(&self, message: &Message) {
        if let (Some(store), Some(run_id)) = (&self.store, &self.run_id) {
            let turn = serde_json::to_string(message).unwrap_or_default();
            let _ = store.append_turn(run_id, &turn);
        }
    }

    /// Run one call and describe it to the model. Never panics and never aborts the run: a tool
    /// that refuses its arguments is a fact the model is better off knowing than not.
    fn execute(&self, call: &ToolCall) -> Message {
        let arguments = match call.parsed_arguments() {
            Ok(arguments) => arguments,
            // Unreachable through `complete`, which repairs or fails before returning — but the
            // loop does not get to assume that, so the model is told rather than the run dying.
            Err(error) => {
                let refusal = MoshError::InvalidInput(error);
                return observe(&call.id, Err(refusal));
            }
        };
        let result =
            mosh_tools::call(&self.jail, &call.name, &arguments).map_err(explain_refusal);
        observe(&call.id, result)
    }
}

/// A refusal a model can act on. A name this crate does not implement is answered with the names
/// it does, which is the difference between a retry that works and a retry that repeats.
fn explain_refusal(error: MoshError) -> MoshError {
    match error {
        MoshError::InvalidInput(detail) if detail.starts_with("unknown tool") => {
            let advice = "Call one of those names, or answer instead.";
            MoshError::InvalidInput(format!("{detail}. {advice}"))
        }
        other => other,
    }
}
