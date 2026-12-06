//! Core wiring for Mews2: limiter, stop token, and Nemotron client together.
//!
//! This is the one dispatch path every LLM call in the app must go through.
//! The sequence is fixed by MASTER.xml (`stop_token_design`,
//! `request_budget`, and the C4 task brief):
//!
//! 1. `limiter.acquire()` — spend one slot from the shared 40 RPM budget.
//!    If the budget is exhausted the call fails here, before anything is
//!    dispatched, with a `retry_after` the caller can queue on.
//! 2. `token.check()` — check the stop token BEFORE the dispatch, never
//!    during. If the token is cancelled the call fails here and nothing is
//!    dispatched. A dispatch already sent is not recalled; this check is the
//!    point of no return.
//! 3. `client.chat_text(prompt)` — the dispatch itself.
//!
//! Order note: the limiter is acquired before the token check, exactly as
//! specified. That means a cancelled turn still spends one limiter slot.
//! That cost is deliberate and documented: the slot pays for the decision to
//! attempt the turn, and the property that matters, that a cancelled token
//! never dispatches, holds either way. The integration tests assert both
//! facts: a cancelled dispatch makes zero HTTP calls, and the slot it
//! acquired is spent.
//!
//! Budgeted answers use [`dispatch_budgeted`]: one chat answer budgets 3
//! requests at most (MASTER.xml `request_budget`), one scheduled check
//! budgets 3, one feed run budgets 5.

pub use mews2_client::{ChatMessage, ClientError, NemotronClient};
pub use mews2_limiter::{RateLimitError, RateLimiter};
pub use mews2_stop::{StopToken, Stopped};

/// Failure from [`dispatch`] and [`dispatch_budgeted`].
#[derive(Debug)]
pub enum DispatchError {
    /// The stop token was cancelled before dispatch. Nothing was sent.
    Cancelled(Stopped),
    /// The 40 RPM budget was exhausted. Nothing was sent.
    RateLimited(RateLimitError),
    /// The dispatch was attempted and the provider or transport failed.
    Client(ClientError),
}

impl std::fmt::Display for DispatchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DispatchError::Cancelled(e) => write!(f, "cancelled: {e}"),
            DispatchError::RateLimited(e) => write!(f, "rate limited: {e}"),
            DispatchError::Client(e) => write!(f, "client error: {e}"),
        }
    }
}

impl std::error::Error for DispatchError {}

impl From<Stopped> for DispatchError {
    fn from(e: Stopped) -> Self {
        DispatchError::Cancelled(e)
    }
}

impl From<RateLimitError> for DispatchError {
    fn from(e: RateLimitError) -> Self {
        DispatchError::RateLimited(e)
    }
}

impl From<ClientError> for DispatchError {
    fn from(e: ClientError) -> Self {
        DispatchError::Client(e)
    }
}

/// Dispatch one LLM request through the full pipeline: acquire a limiter
/// slot, check the stop token, then dispatch. Returns the assistant reply.
pub fn dispatch(
    client: &NemotronClient,
    limiter: &RateLimiter,
    token: &StopToken,
    prompt: &str,
) -> Result<String, DispatchError> {
    limiter.acquire()?;
    token.check()?;
    Ok(client.chat_text(prompt)?)
}

/// Dispatch one budgeted unit of work that may cost up to `budget` requests
/// (a chat answer budgets 3, a scheduled check budgets 3, a feed run budgets
/// 5). Acquires all `budget` slots up front so a turn can never half-spend
/// its budget, then checks the stop token once and dispatches once. The
/// remaining `budget - 1` slots cover follow-up requests the caller makes
/// through [`dispatch`] with the same limiter and token.
pub fn dispatch_budgeted(
    client: &NemotronClient,
    limiter: &RateLimiter,
    token: &StopToken,
    prompt: &str,
    budget: u32,
) -> Result<String, DispatchError> {
    limiter.acquire_n(budget)?;
    token.check()?;
    Ok(client.chat_text(prompt)?)
}
