//! POST /api/ideas/{id}/build
//! Build the chosen idea. The build runs as a background job under
//! the same 40 RPM limiter, so this handler does not build inline:
//! it validates the idea, enqueues a build row, and returns 202.
//! The background worker picks queued builds up and marks the idea
//! `built` when done. Only an `open` idea can be built; anything
//! already built, retired, or dismissed is rejected with 409.

use http::StatusCode;
use mews2_feed_api::{error_json, idea_buildable, json, require_user, Idea, Supabase};
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

fn idea_id_from_path(path: &str) -> Option<String> {
    // Expected shape: /api/ideas/{id}/build
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();
    match segments.as_slice() {
        ["api", "ideas", id, "build"] => Some(id.to_string()),
        _ => None,
    }
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    if req.method() != "POST" {
        return error_json(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
    }
    let user = require_user(&req).await?;
    let db = Supabase::from_env()?;

    let idea_id = idea_id_from_path(req.uri().path())
        .ok_or_else(|| Error::from("path must be /api/ideas/{id}/build"))?;

    let idea: Option<Idea> = db
        .select_one(
            "ideas",
            &[
                ("id", &format!("eq.{}", idea_id)),
                ("user_id", &format!("eq.{}", user.id)),
            ],
        )
        .await?;
    let idea = match idea {
        Some(idea) => idea,
        None => return error_json(StatusCode::NOT_FOUND, "idea not found"),
    };
    if !idea_buildable(&idea.status) {
        return error_json(
            StatusCode::CONFLICT,
            &format!("idea is {} and cannot be built", idea.status),
        );
    }

    let build: serde_json::Value = db
        .insert_one(
            "idea_builds",
            &serde_json::json!({
                "idea_id": idea.id,
                "user_id": user.id,
                "status": "queued",
            }),
        )
        .await?;

    json(
        StatusCode::ACCEPTED,
        serde_json::json!({
            "build": build,
            "note": "Build queued; the background worker runs it under the 40 RPM limiter.",
        }),
    )
}
