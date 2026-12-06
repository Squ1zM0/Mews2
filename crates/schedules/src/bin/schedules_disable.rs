//! POST /api/schedules/{id}/disable
//! Pause a schedule. It will not run until it is enabled again; re-enable
//! resumes it at its next occurrence (see schedules_enable).

use mews2_schedules::{error, get_schedule, json, path_id, require_auth, Schedule};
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
    if get_schedule(&sb, &jwt, user_id, id).await?.is_none() {
        return error(StatusCode::NOT_FOUND, "schedule not found");
    }

    let resp = sb
        .rest(reqwest::Method::PATCH, "schedules", &jwt)
        .header("Prefer", "return=representation")
        .query(&[
            ("id", format!("eq.{}", id)),
            ("user_id", format!("eq.{}", user_id)),
        ])
        .json(&serde_json::json!({
            "enabled": false,
            "next_run_at": Value::Null,
        }))
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "failed to disable schedule");
    }
    let rows: Vec<Schedule> = resp.json().await.map_err(|e| Error::from(e.to_string()))?;
    match rows.into_iter().next() {
        Some(s) => json(
            StatusCode::OK,
            serde_json::json!({
                "schedule": s,
                "note": "disabled; it will not run until it is enabled again",
            }),
        ),
        None => error(StatusCode::INTERNAL_SERVER_ERROR, "schedule was not updated"),
    }
}

#[tokio::main]
async fn main() {
    run(service_fn(handler)).await.unwrap();
}
