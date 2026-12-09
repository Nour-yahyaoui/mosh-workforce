# Free daily grant and paid plans

Every user gets a **free daily grant of heavy work**. No payment method, no sign-up, no
trial that expires into a wall. A user can open Mosh, ask for a real coding task, revise it,
and fix it once — every day — without paying anything. A larger daily allowance is a paid
plan, and billing is built but switched off (`BILLING_ENABLED=false`), so the free path
stands entirely on its own today.

## What counts

The unit is the **request**, not a token or a dollar.

`max_tokens` is effectively mandatory when calling the provider, so the ceiling of a single
request is known before it is sent. Tokens are not: nobody can know how long an answer will
be until it is over. Counting requests makes the arithmetic exact, the promise sayable
("three heavy tasks a day"), and the worst case bounded — `allowance × max_tokens` per user
per day. It also lets one shared promotional pot serve many people instead of being spent by
one enthusiastic session.

**Heavy work** is anything routed to the coding tier (writing files, applying diffs,
refactoring). **Planning, reasoning and explanation run on the thinking tier and are not
metered** — thinking about a task never costs the user a grant.

## The shipped numbers

| Plan | Heavy requests per day | Reachable today |
|---|---|---|
| Free | **3** | always |
| Pro | **50** | only with `BILLING_ENABLED=true` |

Three is deliberate. One is too few to finish anything real (ask, revise, fix is already
three). Ten is a pot per user, which a shared trial credit cannot fund. Three completes a
small task and leaves the rest of the pot for everyone else.

The day boundary is the **operator's local day**: Africa/Tunis, UTC+1, no daylight saving
(`mosh-quota::calendar`). A reset at "midnight" means the user's midnight, not UTC's.

## Overrides

| Variable | Default | Meaning |
|---|---|---|
| `MOSH_FREE_DAILY_REQUESTS` | `3` | Free heavy requests per local day |
| `MOSH_PRO_DAILY_REQUESTS` | `50` | Paid heavy requests per local day |
| `BILLING_ENABLED` | `false` | When off, `Pro` is not advertised and no payment path is reachable |

`0` and unparsable values fall back to the default on purpose: a limit of zero would look
like a deliberate "feature off" instead of a typo, and would silently refuse everyone.

## Who owns a grant

A grant belongs to a person, not a process:

- signed in → `account:{name}`
- no sign-in → `visitor:{browser fingerprint}`

So one anonymous visitor cannot drain everyone else's share, and signing in does not hand a
stranger someone else's remainder.

**The identity is resolved, not claimed.** With accounts enabled the owner is the account the
gate authenticated from the bearer token, and the `x-mosh-account` header is ignored entirely —
otherwise a signed-in visitor could spend another account's grant, or invent a fresh owner name
per request and never run out. Only in account-less mode (the local desk) is the
`x-mosh-visitor` header used, and it identifies one conversation.

**The plan is not a header either.** It comes from `BILLING_ENABLED` (off by default, so free)
via one function, `quota::current_plan`, used by both `/api/chat` and `/api/quota`. The
`x-mosh-plan` header the desk used to send is gone: a client that can ask for `pro` is a client
that has already upgraded itself. `/api/quota` and `/api/chat` compute the owner the same way,
which is why the meter a user sees is the meter that governs their next request.

## Concurrency: a grant is claimed, never counted-then-used

Two requests arriving together must not both see "1 of 3 used". A read followed by a write
cannot promise that, so permission and consumption are one conditional statement:

```sql
INSERT INTO usage_days (owner, day, used, plan) VALUES ($1, $2, 1, $3)
ON CONFLICT (owner, day) DO UPDATE
  SET used = usage_days.used + 1, plan = EXCLUDED.plan
  WHERE usage_days.used < $4
RETURNING used
```

`RETURNING` yields a row **only** when the `WHERE` held, which makes a returned row the
proof of a grant rather than a count of one. No row means the grant is spent, and the
refusal never advances the counter.

Without a database (local mode, single process) the same rule is enforced in memory behind a
mutex. Both stores answer the same question, and the status response says which one answered
(`"metering": "database" | "memory"`) so a surprising number is explainable.

**The grant is spent on the attempt, not on success.** A request that fails mid-stream has
still reached the provider and been billed. Refunding it would misrepresent the cost and
invite retry loops against a fixed pot.

## What a refusal looks like

`429 Too Many Requests`, with:

```
Retry-After: <seconds until local midnight>
{
  "error": "Your free heavy-work grant for today is used. It resets in about 9 hour(s), at midnight (2026-12-09).",
  "code": "daily_grant_exhausted",
  "quota": { "plan": "free", "used": 3, "allowance": 3, "remaining": 0,
             "percent_used": 100, "resets_at": "2026-12-09",
             "seconds_until_reset": 32000, "metering": "memory" },
  "resets_at": "2026-12-09"
}
```

The client can therefore say "tomorrow" or "in four hours" instead of showing a generic
failure, and the code lets it offer the paid plan without parsing prose.

If the metering store itself cannot answer, heavy work is **refused, not allowed** — running
unmetered against a shared pot is the one failure mode that cannot be undone.

## Reading the allowance

`GET /api/quota` returns the current window **without spending anything** — it is a status
read, safe to poll, and `Cache-Control: no-store`. The desk mirrors it at
`GET /api/desk/brain-proxy/quota`; when the brain is unreachable the mirror answers
`{"quota": null, "offline": true}` rather than an error, so the UI can stay quiet instead of
claiming "no requests left".

## Cost control around the grant

- One Arena key is a **fixed promotional pot with an expiry date**, not a monthly allowance.
  Keys are ordered by expiry, so the soonest-expiring credit is spent first.
- Rate limits are shared per workspace, not per key, so adding keys does not raise the
  ceiling; only the grant below it is per user.
- `402` retires the key and moves on. `422` (a rejected request shape) fails loudly instead
  of spending another account on the same mistake. The provider never falls back on its own,
  so the fallback policy lives here and is deliberate.
- The key is env-only (`ARENA_API_KEY`). It is never logged, never returned by an endpoint,
  and never written into a response body or the desk's stored state.

## Turning billing on later

Nothing in the free path changes when `BILLING_ENABLED=true`: it only makes `Pro`
advertisable and the payment routes reachable. With no payment method on the account today,
that switch must stay off — a paywall on first use would break the one promise this feature
makes.
