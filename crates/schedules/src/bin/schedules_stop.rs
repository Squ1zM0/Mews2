//! POST /api/schedules/{id}/stop
//! Stop a live run. The running `schedule_runs` row is recorded as
//! `cancelled` (a distinct terminal state from `completed`), the schedule's
//! last_status becomes `cancelled` with error_text "stopped by user request",
//! and the owning chat is notified. Steps finished before the stop stand;
//! a dispatch already sent is not recalled. A runonce stopped mid-run is
//! consumed: enabled=false and next_run_at=null. A recurring schedule keeps
//! its enabled state and its next run.

use time::OffsetDateTime;
use mews2_schedules::{
    error, get_schedule, json, notify_owner, path_id, require_auth, running_run, Schedule,
    STOPPED_BY_USER,
};
use serde_json::Value;
use http::StatusCode;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let (sb, user_id, jwt) = match require_auth(&req).await {
        Ok(v) => v,
        Err(resp) => return Ok(resp),
    };
    let id = match path_id(&req) {
        Some(id) => id,
        None => return error(StatusCode::BAD_REQUEST, "schedule id is required"),
    };
    let schedule = match get_schedule(&sb, &jwt, user_id, id).await? {
        Some(s) => s,
        None => return error(StatusCode::NOT_FOUND, "schedule not found"),
    };

    let run = match running_run(&sb, &jwt, id).await? {
        Some(r) => r,
        None => {
            return error(
                StatusCode::CONFLICT,
                "no live run to stop for this schedule",
            )
        }
    };

    let now = OffsetDateTime::now_utc();

    // 1. Cancel the live run. This is the stop token taking effect.
    let resp = sb
        .rest(reqwest::Method::PATCH, "schedule_runs", &jwt)
        .query(&[("id", format!("eq.{}", run.id))])
        .json(&serde_json::json!({
            "status": "cancelled",
            "finished_at": now,
            "result": "Stopped by user request. Steps finished before the stop stand; nothing was undone.",
        }))
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "failed to cancel the run");
    }

    // 2. Record the stop on the schedule itself.
    let mut patch = serde_json::json!({
        "last_status": "cancelled",
        "error_text": STOPPED_BY_USER,
    });
    if schedule.kind == "runonce" {
        // A runonce stopped mid-run does not resume: its schedule is consumed.
        patch["enabled"] = Value::Bool(false);
        patch["next_run_at"] = Value::Null;
    }
    let resp = sb
        .rest(reqwest::Method::PATCH, "schedules", &jwt)
        .header("Prefer", "return=representation")
        .query(&[
            ("id", format!("eq.{}", id)),
            ("user_id", format!("eq.{}", user_id)),
        ])
        .json(&patch)
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "run was cancelled but the schedule could not be updated",
        );
    }
    let rows: Vec<Schedule> = resp.json().await.map_err(|e| Error::from(e.to_string()))?;
    let updated = match rows.into_iter().next() {
        Some(s) => s,
        None => return error(StatusCode::INTERNAL_SERVER_ERROR, "schedule was not updated"),
    };

    // 3. Notify the owning chat (recorded on the run; see lib.rs).
    notify_owner(&sb, &jwt, &run, &schedule.title).await;

    json(
        StatusCode::OK,
        serde_json::json!({
            "schedule": updated,
            "stopped_run_id": run.id,
            "status": "cancelled",
            "note": "in-flight run stopped; worker, subagents, and browser work cancelled; steps finished before the stop stand; a runonce stopped mid-run does not resume",
        }),
    )
}

#[tokio::main]
async fn main() {
    run(service_fn(handler)).await.unwrap();
}
