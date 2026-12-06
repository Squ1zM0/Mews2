//! GET /api/schedules
//! List the caller's schedules, archived excluded by default is a chat
//! concept; here the filters are ?status=<last_status> and ?enabled=true|false.
//! Ordered by next run, soonest first. RLS plus an explicit user_id filter.

use mews2_schedules::{error, json, require_auth};
use serde_json::Value;
use http::StatusCode;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let (sb, user_id, jwt) = match require_auth(&req).await {
        Ok(v) => v,
        Err(resp) => return Ok(resp),
    };

    // Optional filters from the query string.
    let query = req.uri().query().unwrap_or("");
    let mut status_filter: Option<String> = None;
    let mut enabled_filter: Option<bool> = None;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            match k {
                "status" => status_filter = Some(v.to_string()),
                "enabled" => enabled_filter = v.parse().ok(),
                _ => {}
            }
        }
    }

    let mut qb = sb
        .rest(reqwest::Method::GET, "schedules", &jwt)
        .query(&[("user_id", format!("eq.{}", user_id)), ("select", "*".to_string())]);
    if let Some(s) = &status_filter {
        qb = qb.query(&[("last_status", format!("eq.{}", s))]);
    }
    if let Some(e) = enabled_filter {
        qb = qb.query(&[("enabled", format!("eq.{}", e))]);
    }
    let resp = qb
        .query(&[("order", "next_run_at.asc.nullsfirst".to_string())])
        .send()
        .await
        .map_err(|e| Error::from(e.to_string()))?;
    if !resp.status().is_success() {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "failed to list schedules",
        );
    }
    let rows: Value = resp.json().await.map_err(|e| Error::from(e.to_string()))?;
    json(StatusCode::OK, serde_json::json!({ "schedules": rows }))
}

#[tokio::main]
async fn main() {
    run(service_fn(handler)).await.unwrap();
}
