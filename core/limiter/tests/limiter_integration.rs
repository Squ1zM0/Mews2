//! Integration tests for mews2_limiter, from the caller's point of view:
//! one shared limiter, real API, no internals.

use mews2_limiter::{AcquireOutcome, BudgetKind, RateLimiter};
use std::time::Duration;

#[test]
fn forty_first_request_is_queued_never_dropped() {
    let limiter = RateLimiter::new(40);
    for _ in 0..40 {
        assert!(limiter.acquire().is_granted());
    }
    let outcome = limiter.acquire();
    assert!(
        matches!(outcome, AcquireOutcome::Queued { position: 1, .. }),
        "41st request must queue at position 1, got {:?}",
        outcome
    );
    assert_eq!(limiter.queue_len(), 1);
    // The queue holds it: it is not lost.
    assert_eq!(limiter.drain_queue(), 0); // window has not rolled yet
    assert_eq!(limiter.queue_len(), 1);
}

#[test]
fn a_full_minute_of_chat_answers_fits_thirteen_turns() {
    // 40 requests / 3 per chat answer = 13 whole answers, 1 request spare.
    let limiter = RateLimiter::new(40);
    for _ in 0..13 {
        assert_eq!(
            limiter.acquire_budget(BudgetKind::ChatAnswer),
            AcquireOutcome::Granted
        );
    }
    assert_eq!(limiter.used(), 39);
    assert_eq!(limiter.remaining(), 1);
    // The 14th answer needs 3 and only 1 is left: it queues whole.
    assert!(matches!(
        limiter.acquire_budget(BudgetKind::ChatAnswer),
        AcquireOutcome::Queued { .. }
    ));
    assert_eq!(limiter.used(), 39);
}

#[test]
fn degraded_mode_blocks_dispatch_and_reports_plainly() {
    let limiter = RateLimiter::new(40);
    limiter.record_429(Some(Duration::from_secs(30)));
    assert!(limiter.is_degraded());
    assert!(matches!(
        limiter.acquire(),
        AcquireOutcome::Degraded { .. }
    ));
    let message = limiter.degraded_message();
    assert!(message.contains("40 requests per minute"));
    assert_eq!(limiter.used(), 0);
    limiter.record_success();
    assert!(!limiter.is_degraded());
    assert!(limiter.acquire().is_granted());
}
