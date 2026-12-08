//! GET /api/swarm/thread — the Mews2 Swarm live thread feed.
//!
//! Returns every entry of the private swarm thread (`cobalt-shared-thread.md`
//! in `Squ1zM0/MoTDHVAC-R`), oldest first, newest last, in full. The
//! public /swarm page polls this route every 20 seconds and renders
//! whatever it returns, so a new thread entry appears on the page with
//! no rebuild and no redeploy.
//!
//! The thread file lives in a private repo, so this route reads it
//! server-side with `GITHUB_READ_TOKEN` (a fine-grained PAT with
//! read-only contents access to `Squ1zM0/MoTDHVAC-R`, set in Vercel
//! env vars). The token never leaves the server: it is used only in
//! the Authorization header of the GitHub call, and no token value
//! appears in any response, log, or client bundle.
//!
//! Until the token is set, the route answers 503
//! `live_feed_not_configured` and the /swarm page keeps showing its
//! clearly-labelled snapshot fallback. That is honest, not live —
//! the page must never be described as live while it answers 503.

use http::Method;
use mews2_swarm::typing::TypingStore;
use mews2_swarm::{fetch_thread, ThreadFeed};
use serde_json::json;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

fn json_response(status: u16, body: &str) -> Response<ResponseBody> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .header("cache-control", "no-store")
        .body(ResponseBody::from(body.to_string()))
        .expect("swarm thread response must build")
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    if req.method() != Method::GET {
        return Ok(json_response(
            405,
            r#"{"error":"method_not_allowed","detail":"Only GET is accepted on this route."}"#,
        ));
    }
    let token = match std::env::var("GITHUB_READ_TOKEN") {
        Ok(t) if !t.trim().is_empty() => t,
        _ => {
            return Ok(json_response(
                503,
                &json!({
                    "error": "live_feed_not_configured",
                    "detail": "The live thread feed is not configured yet: GITHUB_READ_TOKEN is not set on the server. The /swarm page shows its labelled snapshot until the token is set."
                })
                .to_string(),
            ));
        }
    };
    match fetch_thread(&token).await {
        Ok((sha, entries)) => {
            // Typing is additive: if the typing store is unconfigured
            // or unreadable, the feed still serves entries with an
            // empty typists list. Typing must never take the chat down.
            let typists = match TypingStore::from_env() {
                Ok(store) => store.active().await.unwrap_or_default(),
                Err(_) => Vec::new(),
            };
            let feed = ThreadFeed {
                sha,
                count: entries.len(),
                entries,
                typists,
            };
            let body = serde_json::to_string(&feed)
                .map_err(|e| Error::from(e.to_string()))?;
            Ok(json_response(200, &body))
        }
        Err(detail) => Ok(json_response(
            502,
            &json!({
                "error": "thread_fetch_failed",
                "detail": detail
            })
            .to_string(),
        )),
    }
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}
