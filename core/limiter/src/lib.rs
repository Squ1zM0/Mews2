//! Central rate limiter for Mews2.
//!
//! Source of truth: `~/workspace/mews2/MASTER.xml`, sections `llm`,
//! `request_budget`, and `architecture`.
//!
//! Rules enforced here:
//! - The ceiling is 40 LLM requests per minute for the whole app, counted
//!   per request, not per token (NVIDIA free tier, Nemotron 3.5 Lightning).
//! - Every agent turn, subagent, retry, and background job draws from the
//!   same limiter. There is no per-user or per-feature budget.
//! - A turn reserves its whole budget atomically. A chat answer budgets 3
//!   requests, a scheduled check 3, a feed run 5, an ideas refresh 5, a
//!   subagent turn 3 per step plus 1 for its final summary. A turn that
//!   cannot reserve its full budget is queued whole, never started and
//!   stalled halfway.
//! - When the limit is hit, the caller is told plainly: the outcome says
//!   queued or degraded, with the position in the queue and the time of the
//!   next window. A request is never silently dropped.
//! - A 429 from the provider enters degraded mode with exponential backoff
//!   and honours the provider's Retry-After. While degraded, `acquire`
//!   reports degraded instead of granting.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Length of one rate-limit window. The NVIDIA free tier counts requests
/// per minute, so the window is 60 seconds.
pub const WINDOW: Duration = Duration::from_secs(60);

/// The whole-app ceiling: 40 requests per minute.
pub const DEFAULT_LIMIT_PER_MINUTE: u32 = 40;

/// Backoff cap for 429 responses. Never wait longer than this between
/// retries; the caller should surface degraded mode instead of retrying
/// forever.
pub const MAX_BACKOFF: Duration = Duration::from_secs(60);

/// A unit of work that draws LLM requests, with the budget MASTER.xml
/// assigns it in `request_budget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetKind {
    /// One chat answer: usually 2 requests (search plus answer), 3 at most.
    ChatAnswer,
    /// One subagent step: same as a chat answer per step.
    SubagentStep,
    /// One subagent final summary.
    SubagentSummary,
    /// One scheduled check.
    ScheduledCheck,
    /// One feed generation run.
    FeedRun,
    /// One ideas refresh run.
    IdeasRefresh,
}

impl BudgetKind {
    /// Requests reserved for one unit of this kind.
    pub fn budget(self) -> u32 {
        match self {
            BudgetKind::ChatAnswer => 3,
            BudgetKind::SubagentStep => 3,
            BudgetKind::SubagentSummary => 1,
            BudgetKind::ScheduledCheck => 3,
            BudgetKind::FeedRun => 5,
            BudgetKind::IdeasRefresh => 5,
        }
    }
}

/// What `acquire` returns. Every outcome is explicit: there is no silent
/// drop and no silent grant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AcquireOutcome {
    /// The request (or the whole turn budget) is granted now.
    Granted,
    /// The limit for this minute is used up. The request is queued, not
    /// dropped: `position` is 1-based in the queue, `wait` is how long
    /// until the next window opens and the queue starts draining.
    Queued { position: usize, wait: Duration },
    /// The provider answered 429 or the limiter is backing off. The caller
    /// must tell the user plainly that the limit is hit and when the next
    /// window opens. `retry_after` is when to try again.
    Degraded { reason: String, retry_after: Duration },
}

impl AcquireOutcome {
    /// True only when the caller may dispatch now.
    pub fn is_granted(&self) -> bool {
        matches!(self, AcquireOutcome::Granted)
    }
}

/// One queued waiter. The limiter itself does not run the waiters; it
/// records them so the caller can report position and drain them in order
/// when the next window opens.
#[derive(Debug, Clone)]
struct Waiter {
    requests: u32,
    enqueued_at: Instant,
}

#[derive(Debug)]
struct State {
    window_start: Instant,
    used: u32,
    queue: VecDeque<Waiter>,
    /// Set when a 429 was recorded; cleared when its retry time passes.
    degraded_until: Option<Instant>,
    degraded_reason: Option<String>,
    /// Consecutive 429s, for exponential backoff.
    backoff_attempts: u32,
}

/// Central rate limiter. Cheap to clone: the state lives behind one mutex
/// and every clone shares it. One instance per process, shared by every
/// agent turn, subagent, retry, and background job.
#[derive(Debug)]
pub struct RateLimiter {
    limit_per_minute: u32,
    state: Mutex<State>,
}

impl RateLimiter {
    /// Create a limiter with the given per-minute request ceiling.
    /// Production use is `RateLimiter::new(40)`.
    pub fn new(limit_per_minute: u32) -> Self {
        RateLimiter {
            limit_per_minute,
            state: Mutex::new(State {
                window_start: Instant::now(),
                used: 0,
                queue: VecDeque::new(),
                degraded_until: None,
                degraded_reason: None,
                backoff_attempts: 0,
            }),
        }
    }

    /// The ceiling this limiter enforces.
    pub fn limit_per_minute(&self) -> u32 {
        self.limit_per_minute
    }

    /// Requests already used in the current window.
    pub fn used(&self) -> u32 {
        let mut state = self.state.lock().unwrap();
        self.roll_window(&mut state);
        state.used
    }

    /// Requests still available in the current window.
    pub fn remaining(&self) -> u32 {
        self.limit_per_minute.saturating_sub(self.used())
    }

    /// Time until the current window ends and the next window opens.
    pub fn reset_in(&self) -> Duration {
        let mut state = self.state.lock().unwrap();
        self.roll_window(&mut state);
        state.window_start + WINDOW - Instant::now()
    }

    /// Number of turns currently queued.
    pub fn queue_len(&self) -> usize {
        self.state.lock().unwrap().queue.len()
    }

    /// How long the oldest queued turn has been waiting, or `None` when
    /// the queue is empty. Lets the caller report queue age, not just
    /// queue length.
    pub fn oldest_wait(&self) -> Option<Duration> {
        let state = self.state.lock().unwrap();
        state
            .queue
            .front()
            .map(|waiter| waiter.enqueued_at.elapsed())
    }

    /// True while the limiter is in degraded mode after a 429.
    pub fn is_degraded(&self) -> bool {
        let state = self.state.lock().unwrap();
        match state.degraded_until {
            Some(until) => Instant::now() < until,
            None => false,
        }
    }

    /// Acquire one request. The common case: a single LLM dispatch.
    pub fn acquire(&self) -> AcquireOutcome {
        self.acquire_many(1)
    }

    /// Acquire the whole budget for one unit of work, atomically. Either
    /// the full budget is granted, or the whole turn is queued. A turn is
    /// never granted half its budget and then left stalled.
    pub fn acquire_budget(&self, kind: BudgetKind) -> AcquireOutcome {
        self.acquire_many(kind.budget())
    }

    /// Acquire `n` requests atomically.
    pub fn acquire_many(&self, n: u32) -> AcquireOutcome {
        let mut state = self.state.lock().unwrap();
        self.roll_window(&mut state);

        if let Some(until) = state.degraded_until {
            let now = Instant::now();
            if now < until {
                return AcquireOutcome::Degraded {
                    reason: state
                        .degraded_reason
                        .clone()
                        .unwrap_or_else(|| "provider rate limit".to_string()),
                    retry_after: until - now,
                };
            }
            state.degraded_until = None;
            state.degraded_reason = None;
        }

        if state.used + n <= self.limit_per_minute {
            state.used += n;
            return AcquireOutcome::Granted;
        }

        state.queue.push_back(Waiter {
            requests: n,
            enqueued_at: Instant::now(),
        });
        let position = state.queue.len();
        AcquireOutcome::Queued {
            position,
            wait: self.window_remaining_locked(&state),
        }
    }

    /// Record a successful provider response. Resets the 429 backoff count.
    pub fn record_success(&self) {
        let mut state = self.state.lock().unwrap();
        state.backoff_attempts = 0;
        state.degraded_until = None;
        state.degraded_reason = None;
    }

    /// Record a 429 from the provider. Enters degraded mode for at least
    /// the provider's Retry-After, or the exponential backoff delay when
    /// no Retry-After was given. Returns the delay the caller should wait.
    pub fn record_429(&self, retry_after: Option<Duration>) -> Duration {
        let mut state = self.state.lock().unwrap();
        state.backoff_attempts = state.backoff_attempts.saturating_add(1);
        let backoff = backoff_delay(state.backoff_attempts);
        let delay = match retry_after {
            Some(given) => given.max(backoff),
            None => backoff,
        }
        .min(MAX_BACKOFF);
        state.degraded_until = Some(Instant::now() + delay);
        state.degraded_reason = Some(format!(
            "provider answered 429 (attempt {})",
            state.backoff_attempts
        ));
        delay
    }

    /// Drain the queue at the start of a new window, granting waiters in
    /// order while the fresh window has room. Returns how many waiters
    /// were granted. Callers call this when `reset_in` elapses; the
    /// limiter never dispatches on its own.
    pub fn drain_queue(&self) -> usize {
        let mut state = self.state.lock().unwrap();
        self.roll_window(&mut state);
        let mut granted = 0;
        while let Some(waiter) = state.queue.front() {
            if state.used + waiter.requests <= self.limit_per_minute {
                let waiter = state.queue.pop_front().unwrap();
                state.used += waiter.requests;
                granted += 1;
            } else {
                break;
            }
        }
        granted
    }

    /// Plain-language status for the user, for degraded mode: what is hit
    /// and when the next window opens. Never silently drop a turn; the
    /// caller reports this text.
    pub fn degraded_message(&self) -> String {
        let mut state = self.state.lock().unwrap();
        self.roll_window(&mut state);
        match state.degraded_until {
            Some(until) if Instant::now() < until => format!(
                "The 40 requests per minute limit is hit. Try again in {} seconds, when the next window opens.",
                (until - Instant::now()).as_secs().max(1)
            ),
            _ => format!(
                "The 40 requests per minute limit is hit for this minute. The next window opens in {} seconds.",
                self.window_remaining_locked(&state).as_secs().max(1)
            ),
        }
    }

    /// Move to a fresh window when the current one has elapsed. Also
    /// clears a degraded flag whose time has passed.
    fn roll_window(&self, state: &mut State) {
        let now = Instant::now();
        if now.duration_since(state.window_start) >= WINDOW {
            state.window_start = now;
            state.used = 0;
        }
        if let Some(until) = state.degraded_until {
            if now >= until {
                state.degraded_until = None;
                state.degraded_reason = None;
            }
        }
    }

    fn window_remaining_locked(&self, state: &State) -> Duration {
        let end = state.window_start + WINDOW;
        end.saturating_duration_since(Instant::now())
    }
}

/// Exponential backoff for 429s: 1s, 2s, 4s, 8s, 16s, 32s, capped at
/// `MAX_BACKOFF`. Attempt numbers start at 1. Deterministic, no jitter:
/// jitter belongs to the caller if it retries from more than one process.
pub fn backoff_delay(attempt: u32) -> Duration {
    if attempt == 0 {
        return Duration::from_secs(0);
    }
    let shift = attempt.saturating_sub(1).min(6);
    Duration::from_secs(1 << shift).min(MAX_BACKOFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_limiter_starts_empty_with_full_budget() {
        let limiter = RateLimiter::new(40);
        assert_eq!(limiter.limit_per_minute(), 40);
        assert_eq!(limiter.used(), 0);
        assert_eq!(limiter.remaining(), 40);
        assert_eq!(limiter.queue_len(), 0);
        assert!(!limiter.is_degraded());
    }

    #[test]
    fn forty_first_request_in_the_same_minute_is_queued_not_dropped() {
        let limiter = RateLimiter::new(40);
        for _ in 0..40 {
            assert_eq!(limiter.acquire(), AcquireOutcome::Granted);
        }
        assert_eq!(limiter.remaining(), 0);
        let outcome = limiter.acquire();
        match outcome {
            AcquireOutcome::Queued { position, wait } => {
                assert_eq!(position, 1);
                assert!(wait > Duration::from_secs(0));
                assert!(wait <= WINDOW);
            }
            other => panic!("41st request must be queued, got {:?}", other),
        }
        // The queued request is recorded, not dropped: the queue holds it.
        assert_eq!(limiter.queue_len(), 1);
        // A second over-limit request queues behind the first.
        match limiter.acquire() {
            AcquireOutcome::Queued { position, .. } => assert_eq!(position, 2),
            other => panic!("42nd request must queue at position 2, got {:?}", other),
        }
        assert_eq!(limiter.queue_len(), 2);
    }

    #[test]
    fn queued_requests_are_never_silently_dropped_on_drain() {
        let limiter = RateLimiter::new(2);
        assert_eq!(limiter.acquire(), AcquireOutcome::Granted);
        assert_eq!(limiter.acquire(), AcquireOutcome::Granted);
        assert!(matches!(
            limiter.acquire(),
            AcquireOutcome::Queued { position: 1, .. }
        ));
        // Window has not rolled, so nothing can drain yet.
        assert_eq!(limiter.drain_queue(), 0);
        assert_eq!(limiter.queue_len(), 1);
    }

    #[test]
    fn turn_budget_is_atomic_never_half_granted() {
        let limiter = RateLimiter::new(40);
        // Use 38 of 40, then a feed run needs 5: it must queue whole.
        for _ in 0..38 {
            assert_eq!(limiter.acquire(), AcquireOutcome::Granted);
        }
        assert_eq!(limiter.remaining(), 2);
        match limiter.acquire_budget(BudgetKind::FeedRun) {
            AcquireOutcome::Queued { position, .. } => assert_eq!(position, 1),
            other => panic!("feed run needing 5 with 2 left must queue, got {:?}", other),
        }
        // Nothing was consumed by the failed reservation.
        assert_eq!(limiter.used(), 38);
        assert_eq!(limiter.remaining(), 2);
        // A chat answer needing 3 also queues; a subagent summary needing
        // 1 fits and is granted.
        assert!(matches!(
            limiter.acquire_budget(BudgetKind::ChatAnswer),
            AcquireOutcome::Queued { .. }
        ));
        assert_eq!(
            limiter.acquire_budget(BudgetKind::SubagentSummary),
            AcquireOutcome::Granted
        );
        assert_eq!(limiter.used(), 39);
    }

    #[test]
    fn budgets_match_master_xml() {
        assert_eq!(BudgetKind::ChatAnswer.budget(), 3);
        assert_eq!(BudgetKind::SubagentStep.budget(), 3);
        assert_eq!(BudgetKind::SubagentSummary.budget(), 1);
        assert_eq!(BudgetKind::ScheduledCheck.budget(), 3);
        assert_eq!(BudgetKind::FeedRun.budget(), 5);
        assert_eq!(BudgetKind::IdeasRefresh.budget(), 5);
    }

    #[test]
    fn backoff_doubles_and_caps() {
        assert_eq!(backoff_delay(0), Duration::from_secs(0));
        assert_eq!(backoff_delay(1), Duration::from_secs(1));
        assert_eq!(backoff_delay(2), Duration::from_secs(2));
        assert_eq!(backoff_delay(3), Duration::from_secs(4));
        assert_eq!(backoff_delay(4), Duration::from_secs(8));
        assert_eq!(backoff_delay(5), Duration::from_secs(16));
        assert_eq!(backoff_delay(6), Duration::from_secs(32));
        assert_eq!(backoff_delay(7), Duration::from_secs(60));
        assert_eq!(backoff_delay(100), Duration::from_secs(60));
        assert!(backoff_delay(100) <= MAX_BACKOFF);
    }

    #[test]
    fn record_429_enters_degraded_mode_and_acquire_reports_it() {
        let limiter = RateLimiter::new(40);
        let delay = limiter.record_429(None);
        assert_eq!(delay, Duration::from_secs(1));
        assert!(limiter.is_degraded());
        match limiter.acquire() {
            AcquireOutcome::Degraded {
                reason,
                retry_after,
            } => {
                assert!(reason.contains("429"));
                assert!(retry_after > Duration::from_secs(0));
            }
            other => panic!("acquire while degraded must report degraded, got {:?}", other),
        }
        // No request is consumed while degraded.
        assert_eq!(limiter.used(), 0);
        // A second 429 doubles the backoff.
        let delay2 = limiter.record_429(None);
        assert_eq!(delay2, Duration::from_secs(2));
    }

    #[test]
    fn record_429_honours_retry_after_when_it_is_longer() {
        let limiter = RateLimiter::new(40);
        let delay = limiter.record_429(Some(Duration::from_secs(30)));
        assert_eq!(delay, Duration::from_secs(30));
        assert!(limiter.is_degraded());
    }

    #[test]
    fn record_success_clears_degraded_mode() {
        let limiter = RateLimiter::new(40);
        limiter.record_429(None);
        assert!(limiter.is_degraded());
        limiter.record_success();
        assert!(!limiter.is_degraded());
        assert_eq!(limiter.acquire(), AcquireOutcome::Granted);
    }

    #[test]
    fn degraded_message_names_the_limit_and_the_next_window() {
        let limiter = RateLimiter::new(40);
        limiter.record_429(None);
        let message = limiter.degraded_message();
        assert!(message.contains("40 requests per minute"));
        assert!(message.contains("seconds"));
    }

    #[test]
    fn reset_in_is_within_the_window() {
        let limiter = RateLimiter::new(40);
        let reset = limiter.reset_in();
        assert!(reset > Duration::from_secs(0));
        assert!(reset <= WINDOW);
    }

    #[test]
    fn oldest_wait_tracks_queue_age() {
        let limiter = RateLimiter::new(1);
        assert_eq!(limiter.oldest_wait(), None);
        assert_eq!(limiter.acquire(), AcquireOutcome::Granted);
        assert!(matches!(
            limiter.acquire(),
            AcquireOutcome::Queued { position: 1, .. }
        ));
        let wait = limiter.oldest_wait().expect("queue holds one waiter");
        assert!(wait < Duration::from_secs(5));
    }

    #[test]
    fn small_limit_queues_the_third_request() {
        // Same rule as the 41st request, at a limit small enough to test
        // without waiting a minute.
        let limiter = RateLimiter::new(2);
        assert_eq!(limiter.acquire(), AcquireOutcome::Granted);
        assert_eq!(limiter.acquire(), AcquireOutcome::Granted);
        assert!(matches!(
            limiter.acquire(),
            AcquireOutcome::Queued { position: 1, .. }
        ));
    }
}
