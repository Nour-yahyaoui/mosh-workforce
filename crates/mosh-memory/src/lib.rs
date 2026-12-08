//! mosh-memory — Short-term, long-term and project memory.
//!
//! Owns summarisation of long conversations, typed long-term facts, embedding-based
//! retrieval, project notes (`MOSH.md`, `.mosh/notes.md`), and the privacy detector
//! that refuses to store passwords, card numbers, national IDs or secrets.
//!
//! Storage goes through `mosh-store`; this crate decides what is worth remembering
//! and when to forget.
