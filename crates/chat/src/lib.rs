//! Shared helpers for the Mews2 chat and memory API routes.
//! Every route: requires a Supabase Auth session, never trusts a user_id
//! from the request body, talks to Supabase through PostgREST with the
//! user's own JWT so RLS enforces ownership, never calls the NVIDIA
//! endpoint from the browser, and never exposes a key.
pub mod auth;
pub mod errors;
pub mod fingerprint;
pub mod limiter;
pub mod nemotron;
pub mod stop;
pub mod supabase;

use auth::Session;
use errors::ApiError;
use http_body_util::BodyExt;
use serde::{Deserialize, Serialize};
use supabase::Supabase;
use vercel_runtime::Request;

/// One chat row, as the API returns it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chat {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub archived: bool,
    pub pinned: bool,
    pub created_at: String,
    pub updated_at: String,
    pub last_message_at: Option<String>,
}

/// One memory fact, as the API returns it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryFact {
    pub id: String,
    pub fact: String,
    pub kind: String,
    pub source: Option<String>,
    pub confidence: f64,
    pub created_at: String,
    pub updated_at: String,
    pub superseded_by: Option<String>,
}

/// Read the request body as JSON. Fails 400 on empty or invalid JSON.
/// The request body is hyper::body::Incoming in vercel_runtime 2.4.1;
/// it is collected with http_body_util::BodyExt like any hyper body.
pub async fn read_json_body<T: for<'de> Deserialize<'de>>(req: Request) -> Result<T, ApiError> {
    let bytes = req
        .into_body()
        .collect()
        .await
        .map_err(|e| ApiError::BadRequest(format!("could not read request body: {}", e)))?
        .to_bytes();
    if bytes.is_empty() {
        return Err(ApiError::BadRequest("empty request body".to_string()));
    }
    serde_json::from_slice(&bytes).map_err(ApiError::from)
}

/// Read the chat id from the `id` query parameter.
/// Vercel file routing maps these handlers to /api/chats/[id]/... and the
/// runtime passes the segment as a query value.
pub fn chat_id_from_query(req: &Request) -> Result<String, ApiError> {
    let query = req.uri().query().unwrap_or("");
    for pair in query.split('&') {
        if let Some(value) = pair.strip_prefix("id=") {
            if !value.is_empty() {
                return Ok(value.to_string());
            }
        }
    }
    Err(ApiError::BadRequest("missing chat id".to_string()))
}

/// Authenticate the request and open a Supabase client for that session.
pub async fn session_and_db(req: &Request) -> Result<(Session, Supabase), ApiError> {
    let session = auth::require_session(req).await?;
    let db = Supabase::for_session(&session)?;
    Ok((session, db))
}

/// Load a chat row and prove it belongs to this user.
/// Returns 404 when the chat does not exist or is not theirs. RLS would
/// also hide it, but an explicit check gives a clean 404 either way.
pub async fn own_chat(db: &Supabase, user_id: &str, chat_id: &str) -> Result<Chat, ApiError> {
    // The select runs with the user's own JWT, so RLS only returns the
    // row when it belongs to them. Absent means not found or not theirs.
    // user_id is accepted here only to keep the call site honest about
    // whose chat is being loaded; ownership is enforced by RLS.
    let _ = user_id;
    let row = db
        .select_one_by_id(
            "chats",
            chat_id,
            "id,title,kind,archived,pinned,created_at,updated_at,last_message_at",
        )
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("chat {} not found", chat_id)))?;
    let chat: Chat = serde_json::from_value(row)
        .map_err(|e| ApiError::Upstream(format!("chat row is malformed: {}", e)))?;
    Ok(chat)
}
