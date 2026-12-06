//! POST /api/chat: send a message in a chat, stream the reply.
//! Order of operations, fixed by MASTER:
//!   1. Authenticate. 2. Load and own the chat. 3. Compute the fingerprint
//!      and reject a duplicate before anything is sent. 4. Check the stop
//!      token. 5. Claim 3 rate-limit slots (one chat answer budget).
//!   6. Insert the user message with its fingerprint, BEFORE the send.
//!   7. Check the stop token again, immediately before the LLM dispatch.
//!   8. Stream the Nemotron reply as server-sent events. 9. When the
//!      stream ends, insert the assistant message with its fingerprint.
//! If the stop token fires mid-stream, the stream ends with a cancelled
//! event, the partial reply is still saved, and the run is cancelled,
//! not completed.

use bytes::Bytes;
use futures_util::StreamExt;
use mews2_chat_api::errors::ApiError;
use mews2_chat_api::fingerprint::fingerprint;
use mews2_chat_api::limiter::{chat_answer_budget, claim};
use mews2_chat_api::nemotron::{stream_completion, ChatMessage};
use mews2_chat_api::stop::{check_not_cancelled, SCOPE_CHAT};
use mews2_chat_api::{own_chat, read_json_body, session_and_db};
use mews2_stop::TerminalState;
use serde::Deserialize;
use http_body_util::StreamBody;
use hyper::body::Frame;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

#[derive(Debug, Deserialize)]
struct ChatRequest {
    chat_id: String,
    message: String,
    #[serde(default)]
    attachments: serde_json::Value,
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
    let body: ChatRequest = read_json_body(req).await?;
    let message = body.message.trim().to_string();
    if message.is_empty() {
        return Err(ApiError::BadRequest("message must not be empty".to_string()));
    }
    if message.len() > 100_000 {
        return Err(ApiError::BadRequest(
            "message is too long (100,000 character limit)".to_string(),
        ));
    }
    let chat = own_chat(&db, &session.user_id, &body.chat_id).await?;
    if chat.archived {
        return Err(ApiError::Conflict(
            "cannot send to an archived chat; unarchive it first".to_string(),
        ));
    }

    // Fingerprint first: a duplicate is rejected before anything is sent.
    let fp = fingerprint(&chat.id, "user", &message);
    let dup = db
        .select(
            "messages",
            &[
                ("select", "id"),
                ("chat_id", &format!("eq.{}", chat.id)),
                ("fingerprint", &format!("eq.{}", fp)),
                ("limit", "1"),
            ],
        )
        .await?;
    if dup.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
        return Err(ApiError::Conflict(
            "this message was already sent in this chat".to_string(),
        ));
    }

    // Stop token, then rate limit, both before the send.
    check_not_cancelled(&db, SCOPE_CHAT, &chat.id).await?;
    claim(&db, &session.user_id, chat_answer_budget()).await?;

    // Record the user message BEFORE the LLM dispatch, fingerprint included.
    let user_row = db
        .insert(
            "messages",
            &serde_json::json!({
                "chat_id": chat.id,
                "role": "user",
                "body": message,
                "attachments": body.attachments,
                "fingerprint": fp,
            }),
        )
        .await?;
    let user_message_id = user_row
        .as_array()
        .and_then(|a| a.first())
        .and_then(|r| r.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    db.update(
        "chats",
        "id",
        &chat.id,
        &serde_json::json!({"last_message_at": OffsetDateTime::now_utc().format(&Rfc3339).unwrap_or_default()}),
    )
    .await?;

    // Recent history for context: last 20 messages, oldest first.
    let history_rows = db
        .select(
            "messages",
            &[
                ("select", "role,body"),
                ("chat_id", &format!("eq.{}", chat.id)),
                ("order", "created_at.desc"),
                ("limit", "20"),
            ],
        )
        .await?;
    // The just-inserted user message is the last turn; the select above
    // already includes it, so nothing is appended here.
    let history: Vec<ChatMessage> = history_rows
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .rev()
        .filter_map(|r| {
            let role = r.get("role")?.as_str()?.to_string();
            let content = r.get("body")?.as_str()?.to_string();
            Some(ChatMessage { role, content })
        })
        .collect();

    // Stop token again, immediately before the LLM dispatch. A dispatch
    // already sent is not recalled; this check is the point of no return.
    check_not_cancelled(&db, SCOPE_CHAT, &chat.id).await?;

    let mut llm_stream = stream_completion(&history).await?;
    let (tx, rx) = mpsc::channel::<Result<Bytes, std::io::Error>>(32);
    let db_for_stream = db.clone();
    let chat_id = chat.id.clone();
    tokio::spawn(async move {
        let mut full_reply = String::new();
        // Terminal state from the canonical stop crate: Cancelled is
        // distinct from Completed, so a stop mid-stream never looks
        // like success. TimedOut cannot occur here; the approval flow
        // owns that state.
        let mut outcome = TerminalState::Completed;
        while let Some(item) = llm_stream.next().await {
            // Stop is re-checked between deltas: it stops the next chunk.
            if mews2_chat_api::stop::is_cancelled(&db_for_stream, SCOPE_CHAT, &chat_id)
                .await
                .unwrap_or(false)
            {
                outcome = TerminalState::Cancelled;
                break;
            }
            match item {
                Ok(delta) => {
                    full_reply.push_str(&delta);
                    let event = serde_json::json!({"type": "delta", "text": delta}).to_string();
                    if tx
                        .send(Ok(Bytes::from(format!("data: {}\n\n", event))))
                        .await
                        .is_err()
                    {
                        outcome = TerminalState::Failed;
                        break;
                    }
                }
                Err(e) => {
                    let event = serde_json::json!({"type": "error", "message": e.message()}).to_string();
                    let _ = tx.send(Ok(Bytes::from(format!("data: {}\n\n", event)))).await;
                    outcome = TerminalState::Failed;
                    break;
                }
            }
        }
        // Save the reply with its fingerprint when the stream ends.
        // A partial reply is still saved when cancelled; a failed stream
        // saves nothing, and a failed stream never sends a done event.
        if outcome != TerminalState::Failed && !full_reply.is_empty() {
            let reply_fp = fingerprint(&chat_id, "assistant", &full_reply);
            let _ = db_for_stream
                .insert(
                    "messages",
                    &serde_json::json!({
                        "chat_id": chat_id,
                        "role": "assistant",
                        "body": full_reply,
                        "attachments": [],
                        "fingerprint": reply_fp,
                    }),
                )
                .await;
        }
        match outcome {
            TerminalState::Cancelled => {
                let event = serde_json::json!({"type": "cancelled", "message": "stopped by user request"}).to_string();
                let _ = tx.send(Ok(Bytes::from(format!("data: {}\n\n", event)))).await;
            }
            TerminalState::Completed => {
                let event = serde_json::json!({
                    "type": "done",
                    "user_message_id": user_message_id,
                    "cancelled": false,
                })
                .to_string();
                let _ = tx.send(Ok(Bytes::from(format!("data: {}\n\n", event)))).await;
            }
            TerminalState::Failed | TerminalState::TimedOut => {}
        }
    });

    // ResponseBody in vercel_runtime 2.4.1 is built from a StreamBody
    // whose items are Result<Frame<Bytes>, Error>. Each SSE chunk becomes
    // one frame. When the sender drops, the stream ends.
    let frame_stream = ReceiverStream::new(rx).map(|r| match r {
        Ok(bytes) => Ok(Frame::data(bytes)),
        Err(e) => Err(Box::new(e) as vercel_runtime::Error),
    });
    Ok(Response::builder()
        .status(http::StatusCode::OK)
        .header("content-type", "text/event-stream")
        .header("cache-control", "no-cache")
        .header("x-accel-buffering", "no")
        .body(ResponseBody::from(StreamBody::new(frame_stream)))
        .expect("streaming response builds"))
}
