//! POST /api/chats: create a side chat.
//! Body: { "title": "..." }. A second main chat is refused: there is
//! exactly one main chat per user, enforced by a unique index in the
//! migration and by this handler. A title longer than 120 characters is
//! refused, matching the chat.rename limit.

use mews2_chat_api::errors::{json_ok, ApiError};
use mews2_chat_api::{read_json_body, session_and_db};
use serde::Deserialize;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[derive(Debug, Deserialize)]
struct CreateChatRequest {
    title: String,
}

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
    if req.method() != http::Method::POST {
        return Err(ApiError::BadRequest("POST only".to_string()));
    }
    let (session, db) = session_and_db(&req).await?;
    let body: CreateChatRequest = read_json_body(req).await?;
    let title = body.title.trim().to_string();
    if title.is_empty() {
        return Err(ApiError::BadRequest("title must not be empty".to_string()));
    }
    if title.chars().count() > 120 {
        return Err(ApiError::BadRequest(
            "title must be at most 120 characters".to_string(),
        ));
    }
    let created = db
        .insert(
            "chats",
            &serde_json::json!({
                "user_id": session.user_id,
                "title": title,
                "kind": "side",
                "archived": false,
                "pinned": false,
            }),
        )
        .await?;
    Ok(json_ok(&created))
}
