//! POST /api/chats/{id}/unarchive: restore an archived chat.
//! The chat id comes from the `id` query parameter. Archiving is hide,
//! not delete, so unarchive is a plain flag flip and the history is
//! intact, exactly as probed live Dec 4 2026.

use mews2_chat_api::errors::{json_ok, ApiError};
use mews2_chat_api::{chat_id_from_query, own_chat, session_and_db};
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

async fn handle(req: &Request) -> Result<Response<ResponseBody>, ApiError> {
    if req.method() != http::Method::POST {
        return Err(ApiError::BadRequest("POST only".to_string()));
    }
    let (session, db) = session_and_db(req).await?;
    let chat_id = chat_id_from_query(req)?;
    let chat = own_chat(&db, &session.user_id, &chat_id).await?;
    if !chat.archived {
        return Ok(json_ok(&serde_json::json!({"id": chat.id, "archived": false})));
    }
    let updated = db
        .update(
            "chats",
            "id",
            &chat.id,
            &serde_json::json!({"archived": false}),
        )
        .await?;
    Ok(json_ok(&updated))
}
