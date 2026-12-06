//! POST /api/feed/brief
//! Edit the feed brief. The brief is one plain text per user.
//!
//! Semantics (MASTER.xml, probe p15):
//! - A real text change bumps the brief version and starts a fresh
//!   feed generation (a row in `feed_generations`, status queued).
//! - Re-saving the identical text changes nothing and starts nothing.
//! - Published posts never rewrite.

use http::StatusCode;
use http_body_util::BodyExt;
use mews2_feed_api::{brief_changed, error_json, json, require_user, FeedBrief, Supabase};
use serde::Deserialize;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[derive(Deserialize)]
struct BriefBody {
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    if req.method() != "POST" {
        return error_json(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
    }
    let user = require_user(&req).await?;
    let db = Supabase::from_env()?;

    // The request body is hyper::body::Incoming in vercel_runtime 2.4.1;
    // collect it with http_body_util::BodyExt before parsing.
    let bytes = req
        .into_body()
        .collect()
        .await
        .map_err(|e| Error::from(format!("body unreadable: {}", e)))?
        .to_bytes();
    let body: BriefBody = serde_json::from_slice(&bytes)
        .map_err(|_| Error::from("body must be JSON with a prompt string"))?;
    let new_prompt = body.prompt.trim().to_string();
    if new_prompt.is_empty() {
        return error_json(StatusCode::BAD_REQUEST, "prompt must not be empty");
    }

    let current: Option<FeedBrief> = db
        .select_one("feed_briefs", &[("user_id", &format!("eq.{}", user.id))])
        .await?;

    match current {
        Some(brief) if !brief_changed(&brief.prompt, &new_prompt) => {
            // Identical text: nothing changes, nothing starts.
            json(
                StatusCode::OK,
                serde_json::json!({
                    "changed": false,
                    "brief": brief,
                    "note": "Brief text is unchanged; no new generation started.",
                }),
            )
        }
        Some(brief) => {
            let next_version = brief.version + 1;
            let updated: FeedBrief = db
                .update(
                    "feed_briefs",
                    &[("user_id", &format!("eq.{}", user.id))],
                    &serde_json::json!({
                        "prompt": new_prompt,
                        "version": next_version,
                    }),
                )
                .await?
                .pop()
                .ok_or_else(|| Error::from("brief update returned no row"))?;
            // A real change starts a fresh generation, queued for the
            // background worker (Vercel Cron, same 40 RPM limiter).
            db.insert_one::<_, serde_json::Value>(
                "feed_generations",
                &serde_json::json!({
                    "user_id": user.id,
                    "brief_version": next_version,
                    "status": "queued",
                }),
            )
            .await?;
            json(
                StatusCode::OK,
                serde_json::json!({
                    "changed": true,
                    "brief": updated,
                    "generation": "queued",
                }),
            )
        }
        None => {
            let created: FeedBrief = db
                .insert_one(
                    "feed_briefs",
                    &serde_json::json!({
                        "user_id": user.id,
                        "prompt": new_prompt,
                        "version": 1,
                    }),
                )
                .await?;
            db.insert_one::<_, serde_json::Value>(
                "feed_generations",
                &serde_json::json!({
                    "user_id": user.id,
                    "brief_version": 1,
                    "status": "queued",
                }),
            )
            .await?;
            json(
                StatusCode::CREATED,
                serde_json::json!({
                    "changed": true,
                    "brief": created,
                    "generation": "queued",
                }),
            )
        }
    }
}
