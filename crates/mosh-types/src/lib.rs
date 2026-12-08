//! mosh-types — Shared domain types and errors.
//!
//! Owns the vocabulary every other crate speaks: `Message`, `Role`, `ToolCall`, `ToolResult`,
//! `Plan`, `Usage`, `Account`, plan tiers, and the typed `MoshError` that replaces stringly
//! errors and panics across the codebase.
//!
//! Nothing here performs I/O, talks HTTP, or knows about Actix. This crate is the lowest
//! layer; it depends only on serde/chrono/thiserror-style crates.
