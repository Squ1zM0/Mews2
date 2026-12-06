//! DELETE /api/chats/{id}: delete a chat and its messages.
//! Irreversible. The client must confirm before calling: there is no
//! undo and no trash for chats. Messages go with the chat through the
//! `on delete cascade` foreign key. The main chat refuses, enforced by
//! the database trigger as well as by this handler.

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
    if req.method() != http::Method::DELETE {
        return Err(ApiError::BadRequest("DELETE only".to_string()));
    }
    let (session, db) = session_and_db(req).await?;
    let chat_id = chat_id_from_query(req)?;
    let chat = own_chat(&db, &session.user_id, &chat_id).await?;
    if chat.kind == "main" {
        return Err(ApiError::Conflict("the main chat cannot be deleted".to_string()));
    }
    let deleted = db.delete("chats", "id", &chat.id).await?;
    let _ = deleted;
    Ok(json_ok(&serde_json::json!({"id": chat.id, "deleted": true})))
}
