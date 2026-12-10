//! mosh-agent — The agent loop and approvals.
//!
//! Owns understand -> plan -> act -> observe -> verify -> answer, the step and token budgets,
//! per-tool approval policy, run cancellation/pause/resume with persisted state, and the
//! verification rounds that feed test failures back to the model.
//!
//! It drives `mosh-tools` through `mosh-sandbox` and `mosh-llm`; it never performs filesystem
//! or process work itself.
//!
//! What exists today is the measured core: [`Loop`] — ask the model, run the read-only tools it
//! asks for, feed the results back — [`observation`] deciding how a result is described, and
//! [`summary`] compressing a transcript that has outgrown its budget.
//!
//! Persistence is an optional [`mosh_store::Store`]: given one, the loop records every turn under
//! a run id, which is what makes a failure diagnosable and a run resumable. Given none, it runs in
//! memory and records nothing.
//!
//! No approvals and no streaming. Approval belongs to writing and running, and neither exists;
//! streaming is a separate mechanism whose value depends on whether the model calls tools reliably
//! at all.

pub mod loop_runner;
pub mod observation;
pub mod summary;

pub use loop_runner::{Loop, Outcome, Stopped, DEFAULT_MAX_ROUNDS};
pub use observation::{observe, UNTRUSTED_NOTE};
pub use summary::{compact, Compacted};
