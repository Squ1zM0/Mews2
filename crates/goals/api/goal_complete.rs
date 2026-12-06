//! POST /api/goals/{id}/complete.
//!
//! Marks a goal completed, or reopens it when the body is
//! `{ "reopen": true }`. Completing keeps history and is reversible:
//! it stamps `completed_at`, reopening clears it, nothing is deleted
//! (MASTER.xml api_surface, data_model). Idempotent: completing an
//! already completed goal, or reopening an already tracking goal,
//! returns the goal unchanged. Requires a Supabase Auth session.
//! Stateless; all state lives in Supabase.

use mews2_goals_api::{
    goal_id_from_path, json_response, parse_json_body, split_request, ApiError,
    CompleteGoalRequest, Supabase,
};
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    match handle(req).await {
        Ok(resp) => Ok(resp),
        Err(e) => Ok(e.into_response()),
    }
}

async fn handle(req: Request) -> Result<Response<ResponseBody>, ApiError> {
    let (parts, body_bytes) = split_request(req).await?;
    if parts.method.as_str() != "POST" {
        return Err(ApiError::BadRequest(format!(
            "method {} is not supported on /api/goals/{{id}}/complete",
            parts.method
        )));
    }
    let goal_id = goal_id_from_path(parts.uri.path())
        .ok_or_else(|| ApiError::BadRequest("missing goal id in path".into()))?;

    // An empty body means "complete". A body of {"reopen": true} reopens.
    let reopen = if body_bytes.is_empty() {
        false
    } else {
        let parsed: CompleteGoalRequest = parse_json_body(&body_bytes)?;
        parsed.reopen
    };

    let supabase = Supabase::from_env()?;
    let auth_header = parts
        .headers
        .get("authorization")
        .and_then(|v| v.to_str().ok());
    let session = supabase.verify_session(auth_header).await?;

    let goal = supabase.set_completed(&session, &goal_id, reopen).await?;
    Ok(json_response(200, &goal))
}
