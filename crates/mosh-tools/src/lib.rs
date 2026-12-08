//! mosh-tools — Tool implementations.
//!
//! Owns every tool the agent can call: filesystem read/list/search/edit/write/delete/
//! move, sandboxed shell, git, code review, test running, web search and safe fetch,
//! and the MCP client. Each tool declares a JSON schema, a timeout, an output cap and
//! tests.
//!
//! Tools receive already-validated paths from `mosh-sandbox` and return structured
//! results; they do not decide whether they are allowed to run.
