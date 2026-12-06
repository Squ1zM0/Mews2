//! POST /api/goals/{id}/entries.
//!
//! Logs a dated progress entry on a goal the caller owns. The entry is
//! appended to the goal's history; entries are fixable or deletable per
//! entry (MASTER.xml data_model, goal_entries). Requires a Supabase
//! Auth session. Stateless; all state lives in Supabase.

use mews2_goals_api::{
    goal_id_from_path, json_response, parse_json_body, split_request, AddEntryRequest,
    ApiError, Supabase,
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
            "method {} is not supported on /api/goals/{{id}}/entries",
            parts.method
        )));
    }
    let goal_id = goal_id_from_path(parts.uri.path())
        .ok_or_else(|| ApiError::BadRequest("missing goal id in path".into()))?;

    let supabase = Supabase::from_env()?;
    let auth_header = parts
        .headers
        .get("authorization")
        .and_then(|v| v.to_str().ok());
    let session = supabase.verify_session(auth_header).await?;

    let body: AddEntryRequest = parse_json_body(&body_bytes)?;
    let entry = supabase.add_entry(&session, &goal_id, body).await?;
    Ok(json_response(201, &entry))
}
