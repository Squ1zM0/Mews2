//! Mews2 stop token.
//!
//! Implements `stop_token_design` from `MASTER.xml`: stop is a first-class
//! server-side token, not a UI hint. One token per unit of work: one per
//! chat turn, one per schedule run, one per subagent, one per browser task.
//!
//! Rules enforced here:
//!
//! * Creating work creates its token in the `cancelled = false` state.
//! * Stop sets `cancelled = true` and records `stopped_by`, `stopped_at`,
//!   and the reason "stopped by user request".
//! * The token is checked BEFORE every dispatch, never during: before each
//!   LLM request, before each connector call, before each checkout
//!   submission, before each send. A dispatch already sent is NOT recalled;
//!   it completes, its cost counts, its effect stands. Stop prevents the
//!   next step only. This is the point of no return, determined Dec 5, 2026.
//! * After a stop, the run is recorded as `cancelled`, a distinct terminal
//!   state from `completed`, `failed`, and `timed_out`.
//! * Timeout is a real stop path, recorded as `timed_out`, not as a denial.
//!
//! The token itself is intentionally transport-agnostic: it lives in
//! Supabase in production so a stop survives a function restart, a VM
//! replacement, and a closed browser tab. This crate is the in-process
//! representation and the check-before-dispatch gate. Persisting a token to
//! Supabase and loading it back is the caller's job; see
//! `StopToken::snapshot` / `StopToken::restore`.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// The reason recorded when a stop is issued by the user.
pub const STOP_REASON_USER_REQUEST: &str = "stopped by user request";

/// Terminal states a unit of work can end in.
///
/// `Cancelled` is deliberately distinct from `Completed`: a closed subagent
/// that lists as done is a trap, so Mews2 must never let a stop look like
/// success.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalState {
    /// The work ran to its natural end.
    Completed,
    /// The work was stopped by the user (or by a stop signal) before it
    /// finished. Steps finished before the stop stand.
    Cancelled,
    /// The work failed with an error.
    Failed,
    /// An approval gating the work timed out. Recorded as timed out, not
    /// as a denial, and the gated action does not run.
    TimedOut,
}

impl fmt::Display for TerminalState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            TerminalState::Completed => "completed",
            TerminalState::Cancelled => "cancelled",
            TerminalState::Failed => "failed",
            TerminalState::TimedOut => "timed_out",
        };
        f.write_str(s)
    }
}

/// Error returned by [`StopToken::check`] when the work has been stopped.
///
/// Callers must treat this as "do not dispatch the next step", not as
/// "undo what was already dispatched". A dispatch already sent is not
/// recalled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stopped {
    /// Who issued the stop.
    pub stopped_by: String,
    /// Unix seconds at which the stop was issued.
    pub stopped_at_unix: u64,
    /// The recorded reason, always [`STOP_REASON_USER_REQUEST`] for a
    /// user-issued stop.
    pub reason: String,
}

impl fmt::Display for Stopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "work stopped by {} at {}: {}",
            self.stopped_by, self.stopped_at_unix, self.reason
        )
    }
}

impl std::error::Error for Stopped {}

/// What kind of work this token belongs to. One token per unit of work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkKind {
    /// One per chat turn.
    ChatTurn,
    /// One per schedule run.
    ScheduleRun,
    /// One per subagent.
    Subagent,
    /// One per browser task.
    BrowserTask,
}

impl fmt::Display for WorkKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            WorkKind::ChatTurn => "chat_turn",
            WorkKind::ScheduleRun => "schedule_run",
            WorkKind::Subagent => "subagent",
            WorkKind::BrowserTask => "browser_task",
        };
        f.write_str(s)
    }
}

/// A first-class server-side stop token for one unit of work.
///
/// Thread-safe: `cancel()` may be called from the thread that receives the
/// stop signal while the worker thread is running, and `check()` is the
/// gate the worker calls before every dispatch.
#[derive(Debug)]
pub struct StopToken {
    /// Stable id of the unit of work this token belongs to.
    pub work_id: String,
    /// Kind of work, for logging and for the owning chat notification.
    pub kind: WorkKind,
    cancelled: AtomicBool,
    stopped_by: std::sync::Mutex<Option<String>>,
    stopped_at_unix: std::sync::Mutex<Option<u64>>,
    reason: std::sync::Mutex<Option<String>>,
}

/// A plain-data snapshot of a token, for persisting it to Supabase and
/// loading it back so a stop survives a function restart, a VM
/// replacement, and a closed browser tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopTokenSnapshot {
    pub work_id: String,
    pub kind: String,
    pub cancelled: bool,
    pub stopped_by: Option<String>,
    pub stopped_at_unix: Option<u64>,
    pub reason: Option<String>,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl StopToken {
    /// Create a token for a unit of work, in the `cancelled = false` state.
    ///
    /// Creating work creates its token; the token is born un-cancelled.
    pub fn new(work_id: impl Into<String>, kind: WorkKind) -> Self {
        StopToken {
            work_id: work_id.into(),
            kind,
            cancelled: AtomicBool::new(false),
            stopped_by: std::sync::Mutex::new(None),
            stopped_at_unix: std::sync::Mutex::new(None),
            reason: std::sync::Mutex::new(None),
        }
    }

    /// Whether this token has been cancelled.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// Issue the stop: set `cancelled = true` and record who stopped it,
    /// when, and why.
    ///
    /// Idempotent: cancelling an already-cancelled token keeps the first
    /// stop's record, so the audit trail shows who stopped it first.
    /// The worker, every subagent, and every browser window under this
    /// token are cancelled by the caller after this returns; streaming
    /// stops; the owning chat is notified.
    pub fn cancel(&self, stopped_by: impl Into<String>) {
        if self.cancelled.swap(true, Ordering::SeqCst) {
            return; // already cancelled; keep the first stop's record
        }
        *self.stopped_by.lock().unwrap() = Some(stopped_by.into());
        *self.stopped_at_unix.lock().unwrap() = Some(now_unix());
        *self.reason.lock().unwrap() = Some(STOP_REASON_USER_REQUEST.to_string());
    }

    /// Who issued the stop, if any.
    pub fn stopped_by(&self) -> Option<String> {
        self.stopped_by.lock().unwrap().clone()
    }

    /// Unix seconds at which the stop was issued, if any.
    pub fn stopped_at_unix(&self) -> Option<u64> {
        *self.stopped_at_unix.lock().unwrap()
    }

    /// The recorded stop reason, if any.
    pub fn reason(&self) -> Option<String> {
        self.reason.lock().unwrap().clone()
    }

    /// The gate: call BEFORE every dispatch, never during.
    ///
    /// Call this before each LLM request, before each connector call,
    /// before each checkout submission, before each send. If it returns
    /// `Err(Stopped)`, do not dispatch the next step. A dispatch already
    /// sent is not recalled by this: it completes, its cost counts, its
    /// effect stands. This function only prevents the next step.
    pub fn check(&self) -> Result<(), Stopped> {
        if !self.is_cancelled() {
            return Ok(());
        }
        Err(Stopped {
            stopped_by: self.stopped_by().unwrap_or_else(|| "unknown".to_string()),
            stopped_at_unix: self.stopped_at_unix().unwrap_or(0),
            reason: self
                .reason()
                .unwrap_or_else(|| STOP_REASON_USER_REQUEST.to_string()),
        })
    }

    /// The terminal state this token's work ends in, given whether the
    /// work itself finished or failed.
    ///
    /// A cancelled token always reports `Cancelled`, even if the worker
    /// happened to finish its current step at the same moment: a stop
    /// must never look like success.
    pub fn terminal_state(&self, finished_ok: bool) -> TerminalState {
        if self.is_cancelled() {
            TerminalState::Cancelled
        } else if finished_ok {
            TerminalState::Completed
        } else {
            TerminalState::Failed
        }
    }

    /// Snapshot the token for persistence (Supabase) and later restore.
    pub fn snapshot(&self) -> StopTokenSnapshot {
        StopTokenSnapshot {
            work_id: self.work_id.clone(),
            kind: self.kind.to_string(),
            cancelled: self.is_cancelled(),
            stopped_by: self.stopped_by(),
            stopped_at_unix: self.stopped_at_unix(),
            reason: self.reason(),
        }
    }

    /// Restore a token from a snapshot loaded from persistence.
    pub fn restore(snapshot: StopTokenSnapshot) -> Self {
        let kind = match snapshot.kind.as_str() {
            "schedule_run" => WorkKind::ScheduleRun,
            "subagent" => WorkKind::Subagent,
            "browser_task" => WorkKind::BrowserTask,
            _ => WorkKind::ChatTurn,
        };
        let token = StopToken::new(snapshot.work_id, kind);
        if snapshot.cancelled {
            token.cancelled.store(true, Ordering::SeqCst);
            *token.stopped_by.lock().unwrap() = snapshot.stopped_by;
            *token.stopped_at_unix.lock().unwrap() = snapshot.stopped_at_unix;
            *token.reason.lock().unwrap() = snapshot.reason;
        }
        token
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_token_is_not_cancelled() {
        let token = StopToken::new("turn-1", WorkKind::ChatTurn);
        assert!(!token.is_cancelled());
        assert_eq!(token.check(), Ok(()));
        assert_eq!(token.stopped_by(), None);
        assert_eq!(token.stopped_at_unix(), None);
        assert_eq!(token.reason(), None);
    }

    #[test]
    fn check_passes_before_cancel() {
        let token = StopToken::new("run-1", WorkKind::ScheduleRun);
        // The gate is called before every dispatch; before any stop it
        // must let the dispatch through.
        assert_eq!(token.check(), Ok(()));
        assert_eq!(token.check(), Ok(()));
    }

    #[test]
    fn check_fails_after_cancel() {
        let token = StopToken::new("agent-1", WorkKind::Subagent);
        token.cancel("freddy");
        assert!(token.is_cancelled());
        let err = token.check().expect_err("check must fail after cancel");
        assert_eq!(err.stopped_by, "freddy");
        assert_eq!(err.reason, STOP_REASON_USER_REQUEST);
        assert!(err.stopped_at_unix > 0);
    }

    #[test]
    fn cancel_records_stopped_by_at_and_reason() {
        let token = StopToken::new("task-1", WorkKind::BrowserTask);
        let before = now_unix();
        token.cancel("freddy");
        let after = now_unix();
        assert_eq!(token.stopped_by().as_deref(), Some("freddy"));
        assert_eq!(token.reason().as_deref(), Some(STOP_REASON_USER_REQUEST));
        let at = token.stopped_at_unix().expect("stopped_at must be set");
        assert!(at >= before && at <= after);
    }

    #[test]
    fn cancel_is_idempotent_and_keeps_first_stop() {
        let token = StopToken::new("turn-2", WorkKind::ChatTurn);
        token.cancel("freddy");
        let first_at = token.stopped_at_unix();
        token.cancel("someone-else");
        assert_eq!(token.stopped_by().as_deref(), Some("freddy"));
        assert_eq!(token.stopped_at_unix(), first_at);
        assert!(token.check().is_err());
    }

    #[test]
    fn cancelled_is_distinct_from_completed_failed_timed_out() {
        assert_ne!(TerminalState::Cancelled, TerminalState::Completed);
        assert_ne!(TerminalState::Cancelled, TerminalState::Failed);
        assert_ne!(TerminalState::Cancelled, TerminalState::TimedOut);
        assert_ne!(TerminalState::Completed, TerminalState::Failed);
        let token = StopToken::new("turn-3", WorkKind::ChatTurn);
        assert_eq!(token.terminal_state(true), TerminalState::Completed);
        assert_eq!(token.terminal_state(false), TerminalState::Failed);
        token.cancel("freddy");
        // A stop must never look like success, even if the worker
        // finished its current step at the same moment.
        assert_eq!(token.terminal_state(true), TerminalState::Cancelled);
        assert_eq!(token.terminal_state(false), TerminalState::Cancelled);
    }

    #[test]
    fn snapshot_and_restore_round_trips_cancelled_state() {
        let token = StopToken::new("run-9", WorkKind::ScheduleRun);
        token.cancel("freddy");
        let snapshot = token.snapshot();
        assert!(snapshot.cancelled);
        assert_eq!(snapshot.work_id, "run-9");
        assert_eq!(snapshot.kind, "schedule_run");
        let restored = StopToken::restore(snapshot);
        assert!(restored.is_cancelled());
        assert!(restored.check().is_err());
        assert_eq!(restored.stopped_by().as_deref(), Some("freddy"));
    }

    #[test]
    fn snapshot_and_restore_round_trips_live_state() {
        let token = StopToken::new("turn-4", WorkKind::ChatTurn);
        let restored = StopToken::restore(token.snapshot());
        assert!(!restored.is_cancelled());
        assert_eq!(restored.check(), Ok(()));
    }
}
