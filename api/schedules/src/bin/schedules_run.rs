//! POST /api/schedules/{id}/run
//! Run a schedule once now, for fixing a block without waiting for the next
//! scheduled occurrence. This handler creates the `schedule_runs` row in
//! `running` state and returns it; the worker picks the run up and executes
//! the schedule body, checking the stop token before every dispatch. The
//! API layer never executes the body itself, so a run started here can
//! still be stopped with POST /api/schedules/{id}/stop.

use time::OffsetDateTime;
use mews2_schedules::{error, get_schedule, json, path_id, require_auth, ScheduleRun};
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
    if !schedule.enabled {
        return error(
            StatusCode::CONFLICT,
            "schedule is disabled; enable it before running it once",
        );
    }

    let now = OffsetDateTime::now_utc();
    let resp = sb
        .rest(reqwest::Method::POST, "schedule_runs", &jwt)
        .header("Prefer", "return=representation")
        .json(&serde_json::json!({
            "schedule_id": id,
            "started_at": now,
            "status": "running",
            "result": "Manual run started by the user.",
        }))
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "failed to start the run");
    }
    let rows: Vec<ScheduleRun> = resp.json().await.map_err(|e| Error::from(e.to_string()))?;
    let run = match rows.into_iter().next() {
        Some(r) => r,
        None => return error(StatusCode::INTERNAL_SERVER_ERROR, "run was not started"),
    };

    // Record the manual run on the schedule itself.
    let _ = sb
        .rest(reqwest::Method::PATCH, "schedules", &jwt)
        .query(&[
            ("id", format!("eq.{}", id)),
            ("user_id", format!("eq.{}", user_id)),
        ])
        .json(&serde_json::json!({
            "last_run_at": now,
            "last_status": "running",
        }))
        .send()
        .await;

    json(
        StatusCode::CREATED,
        serde_json::json!({
            "run": run,
            "note": "run started; the worker executes the schedule body and the stop token is checked before every dispatch",
        }),
    )
}

#[tokio::main]
async fn main() {
    run(service_fn(handler)).await.unwrap();
}
