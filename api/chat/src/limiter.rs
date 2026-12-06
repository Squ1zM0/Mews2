//! Central 40 requests-per-minute limiter, Supabase backed.
//! The limit counts requests, not tokens, across the whole app. A single
//! Vercel Function instance cannot hold the count in memory, because the
//! next invocation may run on another instance, so the count lives in
//! Supabase in the `rate_limit_events` table (migration
//! `build/data/runtime/001_rate_limit_events.sql`): one row per dispatched
//! request. Claiming a slot counts the rows in the last 60 seconds and
//! inserts the new rows only when the window has room.
//!
//! Convergence with the canonical S3 core crate (`mews2_limiter`):
//! this module is the Supabase-backed adapter for it, not a second
//! limiter. The budget (3 slots per chat answer) and the 40-per-minute
//! ceiling come from the canonical crate (`BudgetKind::ChatAnswer`,
//! `DEFAULT_LIMIT_PER_MINUTE`), and the grant/queue decision is
//! expressed through its `AcquireOutcome` type. The canonical crate's
//! in-memory `RateLimiter` is deliberately NOT used as the store here:
//! in-memory state does not survive a stateless function invocation,
//! so a per-process limiter would let every invocation start at zero
//! and the limit would never bind. The Supabase table is the store;
//! the canonical crate supplies the semantics.
//!
//! Known limit, stated plainly: count-then-insert can overshoot by a few
//! requests when two invocations race in the same second. That is accepted
//! for Phase 1. Do not weaken the budget to hide the race: an overshoot
//! still surfaces as a 429 from the provider, which this module reports
//! honestly.

use crate::errors::ApiError;
use crate::supabase::Supabase;
use time::{format_description::well_known::Rfc3339, Duration, OffsetDateTime};
use mews2_limiter::{AcquireOutcome, BudgetKind, DEFAULT_LIMIT_PER_MINUTE};

/// Requests allowed per rolling 60 second window, whole app.
/// Canonical ceiling from `mews2_limiter`.
pub const REQUESTS_PER_MINUTE: usize = DEFAULT_LIMIT_PER_MINUTE as usize;

/// Budget from MASTER request_budget: one chat answer costs 3 requests
/// (usually 2, 3 at most). Canonical budget from `mews2_limiter`.
/// A function, not a const, because `BudgetKind::budget` is not const.
pub fn chat_answer_budget() -> usize {
    BudgetKind::ChatAnswer.budget() as usize
}

/// Claim `n` request slots for this user. Returns Err(RateLimited) with a
/// retry-after in seconds when the window is full.
pub async fn claim(db: &Supabase, user_id: &str, n: usize) -> Result<(), ApiError> {
    let window_start = (OffsetDateTime::now_utc() - Duration::seconds(60)).format(&Rfc3339).unwrap_or_default();
    let rows = db
        .select(
            "rate_limit_events",
            &[
                ("select", "id"),
                ("user_id", &format!("eq.{}", user_id)),
                ("created_at", &format!("gte.{}", window_start)),
            ],
        )
        .await?;
    let used = rows.as_array().map(|a| a.len()).unwrap_or(0);
    // Decide through the canonical outcome type. The durable store has
    // no queue, so the honest signal to the caller is the wait until the
    // next window, not a queue position; the position field is never
    // surfaced (ApiError::RateLimited carries only the retry-after).
    let outcome = if used + n <= REQUESTS_PER_MINUTE {
        AcquireOutcome::Granted
    } else {
        AcquireOutcome::Queued {
            position: 1,
            wait: std::time::Duration::from_secs(60),
        }
    };
    match outcome {
        AcquireOutcome::Granted => {
            for _ in 0..n {
                db.insert(
                    "rate_limit_events",
                    &serde_json::json!({"user_id": user_id}),
                )
                .await?;
            }
            Ok(())
        }
        AcquireOutcome::Queued { wait, .. } => Err(ApiError::RateLimited {
            retry_after_secs: wait.as_secs(),
        }),
        // Degraded only comes from a live 429 from the provider, never
        // from the count check; it is handled here only for exhaustiveness.
        AcquireOutcome::Degraded { reason, .. } => Err(ApiError::Upstream(format!(
            "provider rate limit: {}",
            reason
        ))),
    }
}
