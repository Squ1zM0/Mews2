//! Stop token, checked BEFORE every dispatch, never during.
//! MASTER rule, probed live Dec 4-5 2026: stop is a first-class
//! server-side token, not a UI hint. One token per unit of work. A
//! dispatch already sent is NOT recalled; stop only prevents the next
//! step. Cancelled is a distinct terminal state from completed.
//!
//! Tokens live in Supabase in the `stop_tokens` table (migration
//! `build/data/runtime/002_stop_tokens.sql`): one row per unit of work,
//! `cancelled` set true by the stop call. The token survives a function
//! restart, a VM replacement, and a closed browser tab, because it is
//! not in memory.
//!
//! Convergence with the canonical S3 core crate (`mews2_stop`): this
//! module is the Supabase-backed adapter for it. The durable row is
//! loaded from Supabase, restored into a canonical `StopToken` via its
//! snapshot, and the canonical `check()` is the gate that decides.
//! The recorded reason defaults to the canonical
//! `STOP_REASON_USER_REQUEST` when the row carries none. Terminal
//! states come from the canonical `TerminalState`: a cancelled token
//! always reports `Cancelled`, never `Completed`, so a stop never
//! looks like success.

use crate::errors::ApiError;
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
use crate::supabase::Supabase;
use mews2_stop::{StopToken, StopTokenSnapshot, TerminalState, STOP_REASON_USER_REQUEST};

/// Scope of a stop token. For chat routes the scope is one chat turn.
pub const SCOPE_CHAT: &str = "chat";

/// Map a stored scope string to the canonical kind string for snapshot
/// restore. The chat routes store scope "chat"; the canonical kind is
/// "chat_turn". Unknown scopes restore as ChatTurn, the canonical
/// default.
fn kind_for_scope(scope: &str) -> &'static str {
    match scope {
        "chat" => "chat_turn",
        "schedule_run" => "schedule_run",
        "subagent" => "subagent",
        "browser_task" => "browser_task",
        _ => "chat_turn",
    }
}

/// Load the canonical stop token for this unit of work from Supabase.
/// Returns None when no token row exists yet (the work was never
/// stopped). The row's recorded stop fields round-trip into the
/// canonical snapshot; a cancelled row with no recorded reason falls
/// back to the canonical "stopped by user request".
async fn load_token(
    db: &Supabase,
    scope: &str,
    scope_id: &str,
) -> Result<Option<StopToken>, ApiError> {
    let rows = db
        .select(
            "stop_tokens",
            &[
                (
                    "select",
                    "scope,scope_id,cancelled,stopped_by,stopped_at,reason",
                ),
                ("scope", &format!("eq.{}", scope)),
                ("scope_id", &format!("eq.{}", scope_id)),
                ("limit", "1"),
            ],
        )
        .await?;
    let row = match rows.as_array().and_then(|a| a.first()) {
        Some(row) => row,
        None => return Ok(None),
    };
    let cancelled = row
        .get("cancelled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let stopped_by = row
        .get("stopped_by")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let stopped_at_unix = row
        .get("stopped_at")
        .and_then(|v| v.as_str())
        .and_then(|s| OffsetDateTime::parse(s, &Rfc3339).ok())
        .map(|dt| dt.unix_timestamp() as u64);
    let reason = row
        .get("reason")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| {
            if cancelled {
                Some(STOP_REASON_USER_REQUEST.to_string())
            } else {
                None
            }
        });
    let snapshot = StopTokenSnapshot {
        work_id: scope_id.to_string(),
        kind: kind_for_scope(scope).to_string(),
        cancelled,
        stopped_by,
        stopped_at_unix,
        reason,
    };
    Ok(Some(StopToken::restore(snapshot)))
}

/// True when a cancelled stop token exists for this unit of work.
pub async fn is_cancelled(db: &Supabase, scope: &str, scope_id: &str) -> Result<bool, ApiError> {
    Ok(match load_token(db, scope, scope_id).await? {
        Some(token) => token.is_cancelled(),
        None => false,
    })
}

/// Check the stop token and fail with Cancelled when it is set.
/// Call this BEFORE every dispatch: before the LLM request, before any
/// further tool call, before any send. The decision is the canonical
/// token's `check()`: a dispatch already sent is not recalled.
pub async fn check_not_cancelled(
    db: &Supabase,
    scope: &str,
    scope_id: &str,
) -> Result<(), ApiError> {
    if let Some(token) = load_token(db, scope, scope_id).await? {
        token.check().map_err(|stopped| {
            ApiError::Cancelled(format!(
                "{} (scope {}, id {})",
                stopped.reason, scope, scope_id
            ))
        })?;
    }
    Ok(())
}

/// Terminal state for a unit of work, from the canonical type.
/// A cancelled token always reports `Cancelled`, even if the worker
/// happened to finish its current step at the same moment.
pub fn terminal_state(token: &StopToken, finished_ok: bool) -> TerminalState {
    token.terminal_state(finished_ok)
}
