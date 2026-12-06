//! GET /api/chats: list the user's chats, newest first.
//! Archived chats are hidden by default; `?include_archived=true` shows
//! them. Archive is hide, not delete: archived rows stay in the table.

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
    let include_archived = req
        .uri()
        .query()
        .map(|q| q.contains("include_archived=true"))
        .unwrap_or(false);
    let user_eq = format!("eq.{}", session.user_id);
    let mut params: Vec<(&str, &str)> = vec![
        ("select", "id,title,kind,archived,pinned,created_at,updated_at,last_message_at"),
        ("user_id", user_eq.as_str()),
        ("order", "updated_at.desc"),
    ];
    if !include_archived {
        params.push(("archived", "is.false"));
    }
    let rows = db.select("chats", &params).await?;
    Ok(json_ok(&rows))
}
