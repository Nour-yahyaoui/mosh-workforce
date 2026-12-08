# Neon Database Architect

An explicitly permission-gated local database workflow. Start by asking to create/edit a Neon database in the normal mosh-desk chat,
or type `/neon`. Only the private connection input is a modal; inspection,
questions, edits, review and approval stay in the transcript. All model calls use the
local `/agents` broker with current-chat memory/skills; credentials stay in the
local Rust connection manager. Only the local desk executes the exact reviewed,
Rust-compiled SQL after fresh user approval. See `mosh-desk/NEON.md` for security,
SQL scope, deployment, production limitations and verification.

The package is bundled with the desk and activated locally by the green Plug in
consent. It is not automatically downloaded from GitHub. Installing a catalog
package by itself never grants database access or SQL execution permission.
