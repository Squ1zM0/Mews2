//! POST /api/schedules
//! Create a schedule (cron, hook, reminder, or a single-fire runonce).
//! The next run is computed strictly after now, so a schedule never fires
//! immediately on creation and never backfills.

use time::OffsetDateTime;
use http::StatusCode;
use http_body_util::BodyExt;
use mews2_schedules::{error, json, next_occurrence, require_auth, CreateSchedule, Schedule};
use serde_json::Value;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

const KINDS: [&str; 4] = ["cron", "hook", "reminder", "runonce"];

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let (sb, user_id, jwt) = match require_auth(&req).await {
        Ok(v) => v,
        Err(resp) => return Ok(resp),
    };

    // The request body is a streaming hyper Incoming; collect it first.
    let raw = req
        .into_body()
        .collect()
        .await
        .map_err(|e| Error::from(e.to_string()))?
        .to_bytes();
    let body: Value = match serde_json::from_slice(&raw) {
        Ok(v) => v,
        Err(_) => return error(StatusCode::BAD_REQUEST, "request body must be JSON"),
    };
    let input: CreateSchedule = match serde_json::from_value(body) {
        Ok(v) => v,
        Err(_) => {
            return error(
                StatusCode::BAD_REQUEST,
                "body needs title, kind, schedule, and body",
            )
        }
    };
    if input.title.trim().is_empty() {
        return error(StatusCode::BAD_REQUEST, "title must not be empty");
    }
    if !KINDS.contains(&input.kind.as_str()) {
        return error(
            StatusCode::BAD_REQUEST,
            "kind must be cron, hook, reminder, or runonce",
        );
    }
    if input.body.trim().is_empty() {
        return error(StatusCode::BAD_REQUEST, "body must not be empty");
    }

    let now = OffsetDateTime::now_utc();
    let next = next_occurrence(&input.schedule, &input.kind, now);
    if next.is_none() && input.kind != "runonce" {
        return error(
            StatusCode::BAD_REQUEST,
            "schedule text cannot be parsed (use \"every 1h\" or a 5-field cron)",
        );
    }
    if next.is_none() {
        // A runonce whose time is already past.
        return error(StatusCode::BAD_REQUEST, "runonce time is already in the past");
    }

    let resp = sb
        .rest(reqwest::Method::POST, "schedules", &jwt)
        .header("Prefer", "return=representation")
        .json(&serde_json::json!({
            "user_id": user_id,
            "title": input.title.trim(),
            "kind": input.kind,
            "schedule": input.schedule.trim(),
            "body": input.body,
            "enabled": true,
            "next_run_at": next,
            "last_status": "pending",
        }))
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "failed to create schedule",
        );
    }
    let rows: Vec<Schedule> = resp.json().await.map_err(|e| Error::from(e.to_string()))?;
    match rows.into_iter().next() {
        Some(s) => json(StatusCode::CREATED, serde_json::json!({ "schedule": s })),
        None => error(StatusCode::INTERNAL_SERVER_ERROR, "schedule was not created"),
    }
}

#[tokio::main]
async fn main() {
    run(service_fn(handler)).await.unwrap();
}
