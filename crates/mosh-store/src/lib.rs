//! mosh-store — Persistence behind one trait.
//!
//! Owns the `Store` trait and its two implementations, `PgStore` (Postgres/Neon, cloud) and
//! `SqliteStore` (local mode), plus the migrations both share.
//!
//! Callers depend on the trait, so account mode and local mode run the same code paths and
//! the same test suite against both backends.
