//! Stop token for Mews2.
//!
//! Implements MASTER.xml `stop_token_design`:
//! - Stop is a first-class server-side token, not a UI hint.
//! - One token per unit of work (chat turn, schedule run, subagent, browser task).
//! - The token starts in `cancelled = false`.
//! - `cancel()` sets `cancelled = true` and records who stopped it, when, and why
//!   ("stopped by user request").
//! - `check()` is called BEFORE every dispatch, never during. A dispatch already
//!   sent is not recalled; stop prevents the next step only.
//! - After a stop the run is recorded as `cancelled`, a distinct terminal state
//!   from completed, failed, and timed out.
//!
//! Clones share one cancellation state through an `Arc`, so a token handed to
//! a worker, a subagent, and a browser task all observe the same stop.
//!
//! This is a reference implementation of the specified public interface. The
//! production crate (sibling agent C3) replaces this file with the same
//! interface backed by Supabase persistence, so a stop survives a function
//! restart, a VM replacement, and a closed browser tab.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// Error returned by [`StopToken::check`] when the token has been cancelled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stopped {
    /// Always "stopped by user request" unless a different reason was recorded.
    pub reason: String,
    /// Who issued the stop, when recorded.
    pub stopped_by: Option<String>,
}

impl fmt::Display for Stopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "stopped: {}", self.reason)
    }
}

impl std::error::Error for Stopped {}

#[derive(Debug)]
struct Inner {
    cancelled: AtomicBool,
    stopped_at: Mutex<Option<SystemTime>>,
    stopped_by: Mutex<Option<String>>,
}

/// A cancellation token for one unit of work.
///
/// Cheap to clone: clones share the same cancellation state.
#[derive(Debug, Clone)]
pub struct StopToken {
    inner: Arc<Inner>,
}

impl Default for StopToken {
    fn default() -> Self {
        Self::new()
    }
}

impl StopToken {
    /// Create a token in the `cancelled = false` state.
    pub fn new() -> Self {
        StopToken {
            inner: Arc::new(Inner {
                cancelled: AtomicBool::new(false),
                stopped_at: Mutex::new(None),
                stopped_by: Mutex::new(None),
            }),
        }
    }

    /// Cancel the work behind this token. Records the stop time and the
    /// standard reason. Idempotent: cancelling twice keeps the first time.
    pub fn cancel(&self) {
        self.cancel_by("user");
    }

    /// Cancel, recording who issued the stop.
    pub fn cancel_by(&self, by: &str) {
        let mut at = self.inner.stopped_at.lock().unwrap();
        if at.is_none() {
            *at = Some(SystemTime::now());
            *self.inner.stopped_by.lock().unwrap() = Some(by.to_string());
        }
        self.inner.cancelled.store(true, Ordering::SeqCst);
    }

    /// True once the token has been cancelled.
    pub fn is_cancelled(&self) -> bool {
        self.inner.cancelled.load(Ordering::SeqCst)
    }

    /// Check before a dispatch. Returns `Ok(())` while work may proceed and
    /// `Err(Stopped)` once cancelled. Call this BEFORE every dispatch,
    /// never during one.
    pub fn check(&self) -> Result<(), Stopped> {
        if self.is_cancelled() {
            Err(Stopped {
                reason: "stopped by user request".to_string(),
                stopped_by: self.stopped_by(),
            })
        } else {
            Ok(())
        }
    }

    /// When the stop was recorded, if any.
    pub fn stopped_at(&self) -> Option<SystemTime> {
        *self.inner.stopped_at.lock().unwrap()
    }

    /// Who issued the stop, if recorded.
    pub fn stopped_by(&self) -> Option<String> {
        self.inner.stopped_by.lock().unwrap().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_token_is_not_cancelled() {
        let t = StopToken::new();
        assert!(!t.is_cancelled());
        assert!(t.check().is_ok());
        assert!(t.stopped_at().is_none());
    }

    #[test]
    fn cancel_flips_state_and_records_time() {
        let t = StopToken::new();
        t.cancel();
        assert!(t.is_cancelled());
        assert!(t.stopped_at().is_some());
        assert_eq!(t.stopped_by().as_deref(), Some("user"));
        let err = t.check().unwrap_err();
        assert_eq!(err.reason, "stopped by user request");
    }

    #[test]
    fn cancel_is_idempotent_and_keeps_first_time() {
        let t = StopToken::new();
        t.cancel();
        let first = t.stopped_at().unwrap();
        t.cancel_by("someone-else");
        assert_eq!(t.stopped_at().unwrap(), first);
        assert_eq!(t.stopped_by().as_deref(), Some("user"));
    }

    #[test]
    fn clones_share_cancellation() {
        let t = StopToken::new();
        let other = t.clone();
        t.cancel();
        assert!(other.is_cancelled());
        assert!(other.check().is_err());
    }
}
