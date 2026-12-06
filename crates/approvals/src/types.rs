//! Shared types for the approvals and activity routes.
//! Field names match the `approvals` and `schedule_runs` tables in
//! MASTER.xml data_model.

use time::OffsetDateTime;
use serde::{Deserialize, Serialize};

/// Approval status. `timed_out` is a real terminal state, never a denial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
    TimedOut,
}

/// One row of the `approvals` table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Approval {
    pub id: String,
    pub user_id: String,
    pub action: String,
    pub target: String,
    pub status: ApprovalStatus,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub decided_at: Option<OffsetDateTime>,
    #[serde(default)]
    pub decided_by: Option<String>,
    #[serde(default)]
    pub expires_at: Option<OffsetDateTime>,
    #[serde(default)]
    pub created_at: Option<OffsetDateTime>,
}

/// The decision a user makes on a pending approval.
/// `allow_once` approves this one action only; `allow_always` approves this
/// action and records that the same action is always allowed for this user.
/// Both map to status `approved`; the scope is what differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Approve,
    Deny,
    AllowOnce,
    AllowAlways,
}

/// One entry of the activity log: recent actions across chats, schedules,
/// and approvals, newest first.
#[derive(Debug, Clone, Serialize)]
pub struct ActivityEntry {
    pub kind: String,
    pub title: String,
    pub detail: String,
    pub status: String,
    pub at: OffsetDateTime,
}

/// A schedule run row, as read back from PostgREST, used by /api/activity.
#[derive(Debug, Clone, Deserialize)]
pub struct ScheduleRunRow {
    pub id: String,
    pub schedule_id: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub started_at: Option<OffsetDateTime>,
    #[serde(default)]
    pub finished_at: Option<OffsetDateTime>,
    #[serde(default)]
    pub result_summary: Option<String>,
    /// Filled in by the store from the schedules table; not a DB column.
    #[serde(default, skip)]
    pub schedule_title: String,
}
