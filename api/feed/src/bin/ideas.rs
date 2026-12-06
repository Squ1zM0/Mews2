//! GET /api/ideas
//! List open idea cards, newest first. Every call requires a
//! Supabase Auth session; a user sees only their own ideas.
//! Cards retire after about two weeks past the newest refresh or
//! when done, cancelled, or no longer applies, so only `open`
//! cards are listed by default; `?status=` overrides the filter.

use http::StatusCode;
use mews2_feed_api::{error_json, json, require_user, Idea, Supabase};
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    if req.method() != "GET" {
        return error_json(StatusCode::METHOD_NOT_ALLOWED, "method not allowed");
    }
    let user = require_user(&req).await?;
    let db = Supabase::from_env()?;

    let status = req
        .uri()
        .query()
        .and_then(|q| {
            q.split('&').find_map(|pair| {
                let mut parts = pair.splitn(2, '=');
                match (parts.next(), parts.next()) {
                    (Some("status"), Some(v)) => Some(v.to_string()),
                    _ => None,
                }
            })
        })
        .unwrap_or_else(|| "open".to_string());

    let ideas: Vec<Idea> = db
        .select(
            "ideas",
            &[
                ("user_id", &format!("eq.{}", user.id)),
                ("status", &format!("eq.{}", status)),
                ("order", "created_at.desc"),
            ],
        )
        .await?;

    json(
        StatusCode::OK,
        serde_json::json!({
            "status": status,
            "ideas": ideas,
        }),
    )
}
