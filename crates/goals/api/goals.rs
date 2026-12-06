//! GET /api/goals and POST /api/goals.
//!
//! GET: list the caller's goals, tracking first, newest first inside a
//! status. Query params: `status=tracking|completed|all` (default all),
//! `include_entries=true` to attach each goal's dated progress entries.
//! POST: create a goal, optionally as a subgoal of an existing goal.
//! Exactly one level of subgoals is allowed (MASTER.xml data_model).
//!
//! Both routes require a Supabase Auth session. All state lives in
//! Supabase; this function is stateless.

use mews2_goals_api::{
    json_response, parse_json_body, split_request, ApiError, CreateGoalRequest, Supabase,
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
    let supabase = Supabase::from_env()?;
    let auth_header = parts
        .headers
        .get("authorization")
        .and_then(|v| v.to_str().ok());
    let session = supabase.verify_session(auth_header).await?;

    match parts.method.as_str() {
        "GET" => {
            let query: Vec<(String, String)> = parts
                .uri
                .query()
                .map(|q| {
                    q.split('&')
                        .filter_map(|pair| {
                            let mut it = pair.splitn(2, '=');
                            match (it.next(), it.next()) {
                                (Some(k), Some(v)) => Some((k.to_string(), v.to_string())),
                                _ => None,
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            let status = query
                .iter()
                .find(|(k, _)| k == "status")
                .map(|(_, v)| v.as_str());
            if let Some(s) = status {
                if !matches!(s, "tracking" | "completed" | "all") {
                    return Err(ApiError::BadRequest(
                        "status must be tracking, completed, or all".into(),
                    ));
                }
            }
            let include_entries = query
                .iter()
                .find(|(k, _)| k == "include_entries")
                .map(|(_, v)| v == "true")
                .unwrap_or(false);
            let goals = supabase
                .list_goals(&session, status, include_entries)
                .await?;
            Ok(json_response(200, &goals))
        }
        "POST" => {
            let body: CreateGoalRequest = parse_json_body(&body_bytes)?;
            let goal = supabase.create_goal(&session, body).await?;
            Ok(json_response(201, &goal))
        }
        _ => Err(ApiError::BadRequest(format!(
            "method {} is not supported on /api/goals",
            parts.method
        ))),
    }
}
