# Provider keys

Mosh routes work by **role**, not by "the one model". Two roles exist:

| Role | Work | Provider | Env |
|---|---|---|---|
| `thinking` | planning, reasoning, explanation, summaries | Groq | `GROQ_API_KEY_1..6` |
| `coding` | code, diffs, refactors, long structured output | Arena | `ARENA_API_KEY_1..6` |

The policies differ on purpose.

- **Thinking** uses a wide pool: try every model on the sticky key before spending another
  key. Groq's free tier is cheap enough that breadth is the right response to a limit.
- **Coding** is **pinned** to one model and never rotates. Arena does not fall back to a
  different model by itself, bills per task, and its promotional balance is a fixed pot
  with a hard expiry date. Rotating a failure across models there would spend the wrong
  account twice.

Coding falls back to thinking when no Arena key is set, so a Groq-only setup keeps
working. **Planning never falls back to Arena**: the expensive tier is opt-in, never a
silent default.

---

## 1. Add a key

Put it in the environment, never in a file that is committed:

```bash
# the brain reads these
export GROQ_API_KEY_1=gsk_...
export ARENA_API_KEY_1=sk-arena-...
```

Locally that is `make server`'s environment or `.env` (git-ignored). On Render it is the
service's Environment tab. `.env.example` documents every name with placeholders only.

`ARENA_BASE_URL` defaults to `https://api.arena.ai/v1`; Mosh appends
`/chat/completions`. `ARENA_MODEL` defaults to `coding-router-preview`, the only model
that spends promotional credit.

### Adding the second, third … key

Slot numbers are independent — `ARENA_API_KEY_3` works without `_1` or `_2`. Keys are
trimmed and de-duplicated. **Do not activate all accounts on the same day**: if Arena
starts the expiry clock at first use, spreading activation is what keeps the credit from
evaporating four times over. Check whether an untouched account already shows a date
before using it.

---

## 2. Verify it before trusting it

```bash
curl -s -X POST localhost:8080/api/providers/test \
  -H 'content-type: application/json' \
  -d '{"role":"coding"}'
```

A working key answers with the models the account may call:

```json
{ "ok": true, "served_by": "coding", "provider": "Arena",
  "models": ["coding-router-preview"], "elapsed_ms": 412 }
```

This spends nothing — it calls `GET /v1/models`, which is not billed. A failing key says
why in plain words instead of a status code:

| Response | Meaning | What to do |
|---|---|---|
| `the key is invalid or inactive` | revoked or copied wrong | new key |
| `the account has no credit left, or its balance expired` | the pot is gone | add funds or rotate |
| `this key is not allowed to call that endpoint` | key scope | use the router |
| `the account is rate limited; wait for the reset` | shared workspace limit | wait `Retry-After` |

To see the whole registry — including which slot is active and what is cooling down:

```bash
curl -s localhost:8080/api/providers | jq
```

In the desk: **Settings → Model tiers**. It shows each role, its provider, its models and
its key count. It never shows a key value.

---

## 3. What happens when a key dies

Nothing announces the death of a balance. It starts returning errors, and Mosh reacts by
the *meaning* of the code rather than the number:

| Status / code | Mosh's response |
|---|---|
| `402` `insufficient_credits`, `out_of_credits` | **retire the key**, move to the next slot |
| `401`, `403 invalid_api_key` | **retire the key** |
| `429` | cool the (key, model) for `Retry-After`, then retry |
| `422 billing_unbounded_request` | our bug — every request carries a token budget |
| `422 model_not_allowed` | the key cannot use that model; fail loudly on a pinned tier |
| `5xx`, `408` | short cooldown and retry |

A retired key stays retired until the process restarts. That is deliberate: a key that
reported an expired balance will keep reporting it, and retrying spends latency for
nothing.

---

## 4. Cost discipline

Arena's own Agent Arena data puts a frontier task in the tens of dollars and a cheap one
under a dollar — roughly **35× cost for about 20% quality**. The router hides which model
it picked, so the tier is invisible from inside Mosh.

Consequences that are enforced in code, not by convention:

1. **Arena is never the default.** `/api/chat` with no `role` goes to thinking.
2. **An unknown `role` is rejected**, not downgraded — a typo must not send heavy work to
   the expensive account.
3. **Coding requests are pinned**, so one failure costs one attempt, not one per model.
4. **Every request is bounded** by `GROQ_MAX_COMPLETION_TOKENS` (default 16384), because
   Arena rejects an unbounded request outright.
5. **Sampling is per role**, not one number for everything: `thinking` at 0.6, `coding` at
   0.2. `MOSH_TEMP_THINKING` and `MOSH_TEMP_CODING` override them; a value outside 0.0–1.5,
   or one that is not a number, is ignored with a warning rather than clamped.

Log lines carry route names, model ids and slot numbers — never a key and never a
provider's raw error body, which can echo prompt text.
