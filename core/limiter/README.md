# mews2_limiter

Central rate limiter for Mews2. Micro-builder C2.

Source of truth: `~/workspace/mews2/MASTER.xml`, sections `llm`,
`request_budget`, and `architecture`.

## The rule

40 LLM requests per minute for the whole app, counted per request, not per
token (NVIDIA free tier, Nemotron 3.5 Lightning). Every agent turn,
subagent, retry, and background job draws from this one limiter.

## API

```rust
use mews2_limiter::{AcquireOutcome, BudgetKind, RateLimiter};

let limiter = RateLimiter::new(40);

// One request.
match limiter.acquire() {
    AcquireOutcome::Granted => { /* dispatch now */ }
    AcquireOutcome::Queued { position, wait } => {
        // Tell the user plainly: queued at position N, next window in `wait`.
    }
    AcquireOutcome::Degraded { reason, retry_after } => {
        // Tell the user plainly: limit hit, try again in `retry_after`.
    }
}

// A whole turn, reserved atomically. Never half-granted.
let outcome = limiter.acquire_budget(BudgetKind::ChatAnswer);
```

## Budgets (from MASTER.xml `request_budget`)

| Kind | Requests |
| --- | --- |
| ChatAnswer | 3 |
| SubagentStep | 3 |
| SubagentSummary | 1 |
| ScheduledCheck | 3 |
| FeedRun | 5 |
| IdeasRefresh | 5 |

A turn that cannot reserve its full budget queues whole. Nothing is
consumed by a failed reservation.

## 429 and degraded mode

`record_429(retry_after)` enters degraded mode with exponential backoff
(1s, 2s, 4s, 8s, 16s, 32s, capped at 60s) and honours the provider's
Retry-After when it is longer. While degraded, `acquire` returns
`Degraded` and consumes nothing. `record_success` clears it.
`degraded_message()` returns plain text for the user: what is hit and
when the next window opens. A request is never silently dropped.

## Queue

`acquire` past the limit returns `Queued` with a 1-based position and
the wait until the next window. `drain_queue()` grants waiters in order
when a new window opens; the limiter never dispatches on its own.

## Build and test

Zero dependencies, std only, so this builds offline.

```sh
cargo check
cargo test
```

## Files

- `Cargo.toml` — package `mews2_limiter`, edition 2021, no dependencies.
- `src/lib.rs` — `RateLimiter`, `AcquireOutcome`, `BudgetKind`, backoff,
  plus the unit tests.
- `tests/limiter_integration.rs` — integration tests, including the 41st
  request rule.
- `verification.log` — captured `cargo check` and `cargo test` output.
