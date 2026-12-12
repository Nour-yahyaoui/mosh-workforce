# Roadmap audit: which issues this code already answers

The backlog holds 197 open issues, all labelled `roadmap`, written before most of this tree
existed. Some of them describe mechanisms that are now built. Leaving those open forever makes
finished work look unfinished; closing them on a keyword match would make unfinished work look
finished. This file is the line between the two.

`scripts/audit_roadmap.py` is the executable form of it: for each claim below it searches for a
named mechanism in a named file and fails if the only match is a comment.

## Already built

| Issue | Title | Evidence | What exists |
| --- | --- | --- | --- |
| #141 | retry with exponential backoff and jitter | `crates/mosh-server/src/groq_pool.rs:100` | per-(key, model) cooldown, so a rate-limited key is skipped rather than retried in place |
| #136 | multi-provider model routing with automatic fallback | `crates/mosh-server/src/groq_pool.rs:21` | ordered model chain, sticky key, provider-agnostic (Groq and Arena share the OpenAI shape) |
| #138 | token usage and cost tracking per request | `crates/mosh-server/src/quota.rs:74` | one row per owner per day, incremented with a conditional UPDATE so it cannot overspend |
| #269 | tool output sanitization | `crates/mosh-tools/src/lib.rs:29` | tool output is marked `untrusted` and size-capped with `truncated`, which are the issue's three acceptance criteria (strip, limit, label) |
| #270 | API rate limiting | `crates/mosh-security/src/rate_limit.rs:75` | sliding-window limiter, applied per client in the Actix middleware |
| #271 | CORS tightening | `crates/mosh-security/src/origins.rs:109` | exact origin allow-list; no wildcard, and a test that a lookalike host is refused |
| #264 | prompt injection defense | `crates/mosh-agent/src/observation.rs:29` | tool output enters the context labelled as data, not as instructions |
| #273 | dependency security audit | `.github/workflows/ci.yml:124` | CI runs a secret scan; extend if this is about advisories and not secrets |
| #202 | session expiry and renewal | `crates/mosh-server/src/auth.rs:19` | sessions carry an expiry and are checked on use |

## Deliberately left open

These were probed and the probe was rejected. Each is recorded so nobody re-runs it expecting a
different answer:

| Issue | Why it stays open |
| --- | --- |
| #268 agent code sandboxing | `grep sandbox` hits a doc comment. `crates/mosh-sandbox/src/lib.rs` says the command runner and resource limits are "still to come" — only the path jail exists. Agent code is not executed in a sandbox. |
| #209 metrics endpoint | No `/metrics`. `/health` is not a metrics surface. |
| #191 memory conflict resolution | `conflict` does not appear in `crates/mosh-memory` source. |
| #274 automated secret rotation | Keys are read from the environment and never rotated. |
| #142 per-provider circuit breaker | `groq_pool` parks a key on cooldown. A circuit breaker fails fast per provider; different mechanism. |
| #201 audit log of all actions | 10 `audit()` call sites against 30 write handlers in `apps/desk`. What exists is good — cross-origin refusals are recorded before the handler runs — but "all actions" is not true. |
| #208 structured JSON logging | `env_logger` with its default human format. The issue asks for JSON framing, which is the point of it. |
| #143 mid-stream recovery | `chat_sse.rs` recovers a length-capped answer (`MAX_CONTINUATIONS`) and sends `: keep-alive` heartbeats. It does not recover a dropped connection. |

## The rest

Roughly 180 issues were not probed at all. They describe features that plainly do not exist in
this tree — a public SDK, a CLI, Slack and Discord channels, multi-region deployment, GDPR
handling, an analytics dashboard. Guessing at those would be worse than reading them, so they are
left exactly as they are.
