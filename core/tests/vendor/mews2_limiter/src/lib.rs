//! Central rate limiter for Mews2.
//!
//! Implements MASTER.xml `llm` and `request_budget`:
//! - 40 requests per minute is the hard ceiling for the whole app, not per user.
//! - The limit counts requests, not tokens.
//! - Per-answer budgets: one chat answer costs 3 requests at most (usually 2),
//!   one scheduled check costs 3, one feed run costs 5, one ideas refresh costs 5.
//! - When the limit is hit: queue, back off, and tell the user plainly when
//!   the next window opens. Never silently drop a turn.
//!
//! Token-bucket implementation: the bucket refills continuously at
//! `limit / window`. `acquire()` is non-blocking: it either spends one slot
//! or fails with [`RateLimitError`], which carries `retry_after` so the
//! caller can queue and back off instead of busy-looping.
//!
//! This is a reference implementation of the specified public interface. The
//! production crate (sibling agent C2) replaces this file with the same
//! interface, backed by shared state so the limit holds across function
//! instances.

use std::fmt;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Failure from [`RateLimiter::acquire`]: no slot is available right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitError {
    /// How long to wait before the next slot refills.
    pub retry_after: Duration,
}

impl fmt::Display for RateLimitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "rate limit reached; retry after {:?}",
            self.retry_after
        )
    }
}

impl std::error::Error for RateLimitError {}

#[derive(Debug)]
struct Bucket {
    /// Fractional tokens available right now.
    tokens: f64,
    last_refill: Instant,
}

/// Central limiter: at most `limit` requests per `window`.
#[derive(Debug)]
pub struct RateLimiter {
    limit: u32,
    window: Duration,
    bucket: Mutex<Bucket>,
}

impl RateLimiter {
    /// Create a limiter for `limit_per_minute` requests per 60-second window.
    /// The Mews2 budget is `RateLimiter::new(40)`.
    pub fn new(limit_per_minute: u32) -> Self {
        Self::new_with_window(limit_per_minute, Duration::from_secs(60))
    }

    /// Create a limiter with an explicit window. Used by tests to verify
    /// refill without waiting a full minute; production uses `new(40)`.
    pub fn new_with_window(limit: u32, window: Duration) -> Self {
        RateLimiter {
            limit,
            window,
            bucket: Mutex::new(Bucket {
                tokens: limit as f64,
                last_refill: Instant::now(),
            }),
        }
    }

    /// The configured request ceiling per window.
    pub fn limit(&self) -> u32 {
        self.limit
    }

    /// Whole slots currently available (fractional tokens truncated).
    pub fn available(&self) -> u32 {
        let mut bucket = self.bucket.lock().unwrap();
        self.refill(&mut bucket);
        bucket.tokens.floor() as u32
    }

    /// Spend one slot. `Ok(())` when a slot was available, `Err` with a
    /// `retry_after` when the bucket is empty.
    pub fn acquire(&self) -> Result<(), RateLimitError> {
        self.acquire_n(1)
    }

    /// Spend `n` slots at once, for one budgeted unit of work (a chat answer
    /// budgets 3, a scheduled check budgets 3, a feed run budgets 5). Fails
    /// without spending anything when fewer than `n` slots are available.
    pub fn acquire_n(&self, n: u32) -> Result<(), RateLimitError> {
        let mut bucket = self.bucket.lock().unwrap();
        self.refill(&mut bucket);
        if bucket.tokens >= n as f64 {
            bucket.tokens -= n as f64;
            Ok(())
        } else {
            Err(RateLimitError {
                retry_after: self.time_until_n(&bucket, n),
            })
        }
    }

    fn refill(&self, bucket: &mut Bucket) {
        let now = Instant::now();
        let elapsed = now.duration_since(bucket.last_refill);
        if elapsed.is_zero() {
            return;
        }
        let rate_per_sec = self.limit as f64 / self.window.as_secs_f64();
        bucket.tokens =
            (bucket.tokens + elapsed.as_secs_f64() * rate_per_sec).min(self.limit as f64);
        bucket.last_refill = now;
    }

    fn time_until_n(&self, bucket: &Bucket, n: u32) -> Duration {
        let needed = n as f64 - bucket.tokens;
        if needed <= 0.0 {
            return Duration::ZERO;
        }
        let rate_per_sec = self.limit as f64 / self.window.as_secs_f64();
        let secs = needed / rate_per_sec;
        Duration::from_secs_f64(secs).max(Duration::from_millis(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_limiter_starts_full() {
        let l = RateLimiter::new(40);
        assert_eq!(l.limit(), 40);
        assert_eq!(l.available(), 40);
    }

    #[test]
    fn acquire_spends_one_slot() {
        let l = RateLimiter::new(40);
        assert!(l.acquire().is_ok());
        assert_eq!(l.available(), 39);
    }

    #[test]
    fn acquire_fails_when_empty_and_reports_retry_after() {
        let l = RateLimiter::new(2);
        assert!(l.acquire().is_ok());
        assert!(l.acquire().is_ok());
        let err = l.acquire().unwrap_err();
        assert!(err.retry_after > Duration::ZERO);
    }

    #[test]
    fn acquire_n_is_atomic() {
        let l = RateLimiter::new(3);
        assert!(l.acquire_n(2).is_ok());
        assert!(l.acquire_n(2).is_err());
        // Failed acquire_n spent nothing: one slot is still there.
        assert_eq!(l.available(), 1);
    }

    #[test]
    fn bucket_refills_over_time() {
        let l = RateLimiter::new_with_window(2, Duration::from_millis(200));
        assert!(l.acquire().is_ok());
        assert!(l.acquire().is_ok());
        assert!(l.acquire().is_err());
        std::thread::sleep(Duration::from_millis(250));
        assert!(l.acquire().is_ok());
    }
}
