//! GET /api/feed
//! List feed posts, newest first, with the current brief.
//! Every call requires a Supabase Auth session; a user sees only
//! their own posts (RLS, plus the user_id filter here).

use http::StatusCode;
use mews2_feed_api::{error_json, json, require_user, FeedBrief, FeedPost, Supabase};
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

    let posts: Vec<FeedPost> = db
        .select(
            "feed_posts",
            &[
                ("user_id", &format!("eq.{}", user.id)),
                ("status", "eq.published"),
                ("order", "created_at.desc"),
            ],
        )
        .await?;

    let brief: Option<FeedBrief> = db
        .select_one("feed_briefs", &[("user_id", &format!("eq.{}", user.id))])
        .await?;

    json(
        StatusCode::OK,
        serde_json::json!({
            "brief": brief,
            "posts": posts,
        }),
    )
}
