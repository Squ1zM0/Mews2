//! POST /api/chats/{id}/archive: archive a chat, hide not delete.
//! The chat id comes from the `id` query parameter, because Vercel file
//! routing maps this handler to /api/chats/[id]/archive and the runtime
//! passes the segment as a query value. The main chat refuses: the
//! database trigger enforces it too, so no API bug can archive it.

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
    if chat.kind == "main" {
        return Err(ApiError::Conflict("the main chat cannot be archived".to_string()));
    }
    if chat.archived {
        return Ok(json_ok(&serde_json::json!({"id": chat.id, "archived": true})));
    }
    let updated = db
        .update(
            "chats",
            "id",
            &chat.id,
            &serde_json::json!({"archived": true}),
        )
        .await?;
    Ok(json_ok(&updated))
}
