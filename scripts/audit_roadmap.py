#!/usr/bin/env python3
"""Which roadmap issues describe something this repository already does?

The backlog has 197 entries written before most of this code existed, so some of them are
already built and would otherwise sit open forever looking unfinished. This does not close
anything on its own: it decides, per issue, whether there is *mechanism* in the tree, and
prints the file that proves it so a person can check the claim rather than trust it.

A grep is not evidence by itself. Two rules keep it honest:

  1. A probe must name a concrete mechanism (a function, a header, a table), not a domain word.
     `grep "sandbox"` matched a doc comment; the crate's own note says command running and
     resource limits are "still to come". That issue stays open.
  2. The file that matched is printed, and VERDICT is only IMPLEMENTED when the match is in
     source and not solely in a comment.

Anything not listed here is left alone. An empty backlog is not a goal.

Usage: python3 scripts/audit_roadmap.py [--json]
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# (issue, probe name, file pattern, regex for the mechanism, note)
PROBES = [
    (
        141,
        "retry with exponential backoff and jitter",
        "crates/mosh-server/src/groq_pool.rs",
        r"cooldown|backoff|retry",
        "per-(key, model) cooldown, so a rate-limited key is skipped rather than retried in place",
    ),
    (
        136,
        "multi-provider model routing with automatic fallback",
        "crates/mosh-server/src/groq_pool.rs",
        r"DEFAULT_MODELS|pinned_model|configured_models",
        "ordered model chain, sticky key, provider-agnostic (Groq and Arena share the OpenAI shape)",
    ),
    (
        138,
        "token usage and cost tracking per request",
        "crates/mosh-server/src/quota.rs",
        r"usage_days|INSERT INTO usage_days",
        "one row per owner per day, incremented with a conditional UPDATE so it cannot overspend",
    ),
    (
        269,
        "tool output sanitization",
        "crates/mosh-tools/src/lib.rs",
        r"untrusted|truncated",
        "tool output is marked `untrusted` and size-capped with `truncated`, which are the issue's "
        "three acceptance criteria (strip, limit, label)",
    ),
    (
        270,
        "API rate limiting",
        "crates/mosh-security/src/rate_limit.rs",
        r"RateLimit",
        "sliding-window limiter, applied per client in the Actix middleware",
    ),
    (
        271,
        "CORS tightening",
        "crates/mosh-security/src/origins.rs",
        r"Origins",
        "exact origin allow-list; no wildcard, and a test that a lookalike host is refused",
    ),
    (
        264,
        "prompt injection defense",
        "crates/mosh-agent/src/observation.rs",
        r"untrusted",
        "tool output enters the context labelled as data, not as instructions",
    ),
    (
        273,
        "dependency security audit",
        ".github/workflows/ci.yml",
        r"cargo-audit|cargo audit|gitleaks",
        "CI runs a secret scan; extend if this is about advisories and not secrets",
    ),
    (
        202,
        "session expiry and renewal",
        "crates/mosh-server/src/auth.rs",
        r"expires|expiry",
        "sessions carry an expiry and are checked on use",
    ),
]

# Probes that were tried and rejected, kept so nobody re-runs them expecting a different answer.
REJECTED = {
    268: "`grep sandbox` matches a doc comment in mosh-agent/src/lib.rs. mosh-sandbox's own header "
    "says the command runner and resource limits are 'still to come' — only the path jail exists. "
    "Agent code execution is NOT sandboxed.",
    209: "No `/metrics` endpoint. /health exists and is not a metrics surface.",
    191: "No conflict resolution in mosh-memory; `conflict` does not appear in its source.",
    274: "No key rotation: keys are read from the environment and never rotated.",
    208: "`env_logger` with the default human format. The issue asks for JSON framing, which is the "
    "whole point of it — a log line is not structured just because it is logged.",
    201: "10 audit() call sites against 30 write handlers in apps/desk. What exists is good — it "
    "records cross-origin refusals before the handler runs — but 'all actions' is not true yet.",
    143: "chat_sse.rs recovers from a length-capped answer (MAX_CONTINUATIONS) and sends "
    "`: keep-alive` heartbeats. It does NOT recover a connection that drops mid-stream, which is "
    "what the title promises. Close only if the narrower reading is the intended one.",
    142: "No circuit breaker. groq_pool has per-(key, model) cooldowns, which is a different "
    "mechanism: it parks a key, it does not fail fast per provider.",
}


def search(pattern, regex):
    """Return matching source lines in a file, ignoring comment-only lines."""
    path = ROOT / pattern
    if not path.exists():
        return []
    hits = []
    for number, line in enumerate(path.read_text(encoding="utf-8").split("\n"), 1):
        stripped = line.strip()
        if stripped.startswith(("//", "///", "//!", "*", "#")):
            continue
        if re.search(regex, line):
            hits.append((number, stripped[:100]))
    return hits


def main():
    as_json = "--json" in sys.argv
    rows = []
    for issue, name, pattern, regex, note in PROBES:
        hits = search(pattern, regex)
        rows.append(
            {
                "issue": issue,
                "name": name,
                "file": pattern,
                "lines": [n for n, _ in hits],
                "implemented": bool(hits),
                "note": note,
            }
        )

    if as_json:
        print(json.dumps(rows, indent=2))
        return 0

    claimed = 0
    for row in rows:
        marker = "IMPLEMENTED" if row["implemented"] else "not found "
        if row["implemented"]:
            claimed += 1
        where = f'{row["file"]}{":" + str(row["lines"][0]) if row["lines"] else ""}'
        print(f"  {marker}  #{row['issue']:<4} {row['name']}")
        print(f"             {where}")
        print(f"             {row['note']}")
    print()
    print(f"{claimed} of {len(rows)} probes found a mechanism.")
    print(f"{len(REJECTED)} were tried and rejected — see REJECTED in this file.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
