//! GET /api/memory: list durable memory facts, newest first.
//! Optional `?kind=` filter (fact, preference, decision, relationship,
//! commitment). Superseded facts are hidden by default; a correction
//! supersedes the old claim and keeps the history, it does not silently
//! rewrite it.

use mews2_chat_api::errors::json_ok;
use mews2_chat_api::session_and_db;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    match handle(&req).await {
        Ok(resp) => Ok(resp),
        Err(e) => Ok(e.into_response()),
    }
}

async fn handle(req: &Request) -> Result<Response<ResponseBody>, mews2_chat_api::errors::ApiError> {
    let (session, db) = session_and_db(req).await?;
    let query = req.uri().query().unwrap_or("");
    let mut kind: Option<String> = None;
    for pair in query.split('&') {
        if let Some(value) = pair.strip_prefix("kind=") {
            if !value.is_empty() {
                kind = Some(value.to_string());
            }
        }
    }
    let user_eq = format!("eq.{}", session.user_id);
    let mut params: Vec<(&str, &str)> = vec![
        ("select", "id,fact,kind,source,confidence,created_at,updated_at,superseded_by"),
        ("user_id", user_eq.as_str()),
        ("superseded_by", "is.null"),
        ("order", "created_at.desc"),
    ];
    let kind_eq;
    if let Some(k) = &kind {
        kind_eq = format!("eq.{}", k);
        params.push(("kind", kind_eq.as_str()));
    }
    let rows = db.select("memory", &params).await?;
    Ok(json_ok(&rows))
}
