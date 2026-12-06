//! POST /api/schedules/{id}/enable
//! Re-enable a paused recurring schedule. It resumes at its next scheduled
//! occurrence after re-enable: no immediate fire, no backfill, same id and
//! schedule. A runonce stopped mid-run is consumed and cannot resume.

use time::OffsetDateTime;
use mews2_schedules::{error, get_schedule, json, next_occurrence, path_id, require_auth, Schedule};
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
    if schedule.enabled {
        return json(
            StatusCode::OK,
            serde_json::json!({ "schedule": schedule, "resumed": false, "note": "already enabled" }),
        );
    }

    let now = OffsetDateTime::now_utc();
    let next = next_occurrence(&schedule.schedule, &schedule.kind, now);
    if schedule.kind == "runonce" && next.is_none() {
        // A runonce stopped mid-run (or whose time has passed) is consumed.
        return error(
            StatusCode::CONFLICT,
            "runonce schedule is consumed and cannot resume",
        );
    }
    if next.is_none() {
        return error(
            StatusCode::BAD_REQUEST,
            "schedule text cannot be parsed; fix the schedule before re-enabling",
        );
    }

    let resp = sb
        .rest(reqwest::Method::PATCH, "schedules", &jwt)
        .header("Prefer", "return=representation")
        .query(&[
            ("id", format!("eq.{}", id)),
            ("user_id", format!("eq.{}", user_id)),
        ])
        .json(&serde_json::json!({
            "enabled": true,
            "next_run_at": next,
            "error_text": Value::Null,
        }))
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "failed to enable schedule");
    }
    let rows: Vec<Schedule> = resp.json().await.map_err(|e| Error::from(e.to_string()))?;
    match rows.into_iter().next() {
        Some(s) => json(
            StatusCode::OK,
            serde_json::json!({
                "schedule": s,
                "resumed": true,
                "note": "resumes at its next scheduled occurrence; no backfill, no immediate fire",
            }),
        ),
        None => error(StatusCode::INTERNAL_SERVER_ERROR, "schedule was not updated"),
    }
}

#[tokio::main]
async fn main() {
    run(service_fn(handler)).await.unwrap();
}
