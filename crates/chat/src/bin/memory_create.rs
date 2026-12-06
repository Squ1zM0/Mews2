//! POST /api/memory: save a durable fact, preference, decision,
//! relationship, or commitment.
//! Body: { "fact": "...", "kind": "fact", "source": "...", "confidence": 0.9,
//!         "supersedes": "<memory id, optional>" }.
//! When `supersedes` is given, the old fact is marked superseded by the
//! new row: the history is kept, the old claim is never silently
//! rewritten. Confidence defaults to 1.0 and must be between 0 and 1.

use mews2_chat_api::errors::{json_ok, ApiError};
use mews2_chat_api::{read_json_body, session_and_db};
use serde::Deserialize;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[derive(Debug, Deserialize)]
struct CreateMemoryRequest {
    fact: String,
    kind: String,
    #[serde(default)]
    source: Option<String>,
    #[serde(default = "default_confidence")]
    confidence: f64,
    #[serde(default)]
    supersedes: Option<String>,
}

fn default_confidence() -> f64 {
    1.0
}

const KINDS: [&str; 5] = ["fact", "preference", "decision", "relationship", "commitment"];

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
    let body: CreateMemoryRequest = read_json_body(req).await?;
    let fact = body.fact.trim().to_string();
    if fact.is_empty() {
        return Err(ApiError::BadRequest("fact must not be empty".to_string()));
    }
    if !KINDS.contains(&body.kind.as_str()) {
        return Err(ApiError::BadRequest(format!(
            "kind must be one of: {}",
            KINDS.join(", ")
        )));
    }
    if !(0.0..=1.0).contains(&body.confidence) {
        return Err(ApiError::BadRequest(
            "confidence must be between 0 and 1".to_string(),
        ));
    }
    if let Some(old_id) = &body.supersedes {
        // The old fact must exist and belong to this user, or the
        // supersede is refused. RLS makes a foreign row invisible, so a
        // missing row is a 404 either way.
        let old = db
            .select_one_by_id(
                "memory",
                old_id,
                "id,user_id,superseded_by",
            )
            .await?
            .ok_or_else(|| ApiError::NotFound(format!("memory {} not found", old_id)))?;
        let _ = old;
    }
    let created = db
        .insert(
            "memory",
            &serde_json::json!({
                "user_id": session.user_id,
                "fact": fact,
                "kind": body.kind,
                "source": body.source,
                "confidence": body.confidence,
            }),
        )
        .await?;
    let new_id = created
        .as_array()
        .and_then(|a| a.first())
        .and_then(|r| r.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if let Some(old_id) = &body.supersedes {
        // Mark the old fact superseded by the new row. History is kept.
        let _ = db
            .update(
                "memory",
                "id",
                old_id,
                &serde_json::json!({"superseded_by": new_id}),
            )
            .await;
    }
    Ok(json_ok(&created))
}
