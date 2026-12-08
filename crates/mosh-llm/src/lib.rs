//! mosh-llm — Model providers and routing.
//!
//! Owns the `LlmProvider` trait, the adapters over it (`OpenAiCompat`, `Ollama`, a
//! thin `Groq` config), the key pool with per-(key, model) cooldowns, the fast/strong
//! router, capability flags (tools, streaming, JSON, vision, context length), the
//! JSON-in-text tool fallback, and token accounting.
//!
//! The rest of the system must never name a vendor: adding a provider is a new
//! adapter here, not a change in the agent loop or the server.
