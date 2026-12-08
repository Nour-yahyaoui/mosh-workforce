//! mosh-agent — The agent loop and approvals.
//!
//! Owns understand -> plan -> act -> observe -> verify -> answer, the step and token budgets,
//! per-tool approval policy, run cancellation/pause/resume with persisted state, and the
//! verification rounds that feed test failures back to the model.
//!
//! It drives `mosh-tools` through `mosh-sandbox` and `mosh-llm`; it never performs filesystem
//! or process work itself.
