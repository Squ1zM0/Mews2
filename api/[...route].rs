//! Single Vercel Function entrypoint for the whole Mews2 API.
//!
//! Why one function instead of one file per route: the Vercel Rust
//! runtime turns every `api/*.rs` file into a Serverless Function, and
//! the Hobby plan allows at most 12 functions per deployment while the
//! API surface has 32 routes. A catch-all file `api/[...route].rs`
//! matches every `/api/*` path, so the whole API ships as ONE function
//! and the routing below dispatches to the right handler.
//!
//! Each handler lives where the D1-D7 builders put it, one file per
//! route under `api/<crate>/src/bin/` (goals: `api/goals/api/`). This
//! file includes those bin sources as modules with `#[path]` and calls
//! their `pub async fn handler(req)`; no handler logic is duplicated
//! here and no handler was rewritten for the move. The bins keep their
//! own method checks, so a wrong method still gets their 405, and
//! path parameters (`/api/chats/{id}/archive`, `/api/schedules/{id}/run`,
//! `/api/artifacts/{slug}/share`) still arrive in `req.uri()` exactly
//! as the handlers parse them.
//!
//! The included bins each declare their own `#[tokio::main] fn main`
//! (now an unused module item) and import `run`/`service_fn` for it;
//! both are silenced below because only `handler` is called from here.

#![allow(dead_code)]
#![allow(unused_imports)]

use http::Method;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

// Chat and memory (api/chat crate).
#[path = "../crates/chat/src/bin/chat.rs"]
mod chat_bin;
#[path = "../crates/chat/src/bin/chats_list.rs"]
mod chats_list_bin;
#[path = "../crates/chat/src/bin/chats_create.rs"]
mod chats_create_bin;
#[path = "../crates/chat/src/bin/chats_archive.rs"]
mod chats_archive_bin;
#[path = "../crates/chat/src/bin/chats_unarchive.rs"]
mod chats_unarchive_bin;
#[path = "../crates/chat/src/bin/chats_delete.rs"]
mod chats_delete_bin;
#[path = "../crates/chat/src/bin/memory_list.rs"]
mod memory_list_bin;
#[path = "../crates/chat/src/bin/memory_create.rs"]
mod memory_create_bin;

// Approvals and activity (api/approvals crate).
#[path = "../crates/approvals/src/bin/approvals.rs"]
mod approvals_bin;
#[path = "../crates/approvals/src/bin/decide.rs"]
mod decide_bin;
#[path = "../crates/approvals/src/bin/activity.rs"]
mod activity_bin;

// Feed, ideas, settings (api/feed crate).
#[path = "../crates/feed/src/bin/feed.rs"]
mod feed_bin;
#[path = "../crates/feed/src/bin/feed_brief.rs"]
mod feed_brief_bin;
#[path = "../crates/feed/src/bin/ideas.rs"]
mod ideas_bin;
#[path = "../crates/feed/src/bin/ideas_build.rs"]
mod ideas_build_bin;
#[path = "../crates/feed/src/bin/settings.rs"]
mod settings_bin;

// Goals (api/goals crate; bins live in api/goals/api/).
#[path = "../crates/goals/api/goals.rs"]
mod goals_bin;
#[path = "../crates/goals/api/goal_entries.rs"]
mod goal_entries_bin;
#[path = "../crates/goals/api/goal_complete.rs"]
mod goal_complete_bin;

// Library and artifacts (api/library crate).
#[path = "../crates/library/src/bin/library.rs"]
mod library_bin;
#[path = "../crates/library/src/bin/upload.rs"]
mod upload_bin;
#[path = "../crates/library/src/bin/share.rs"]
mod share_bin;
#[path = "../crates/library/src/bin/unshare.rs"]
mod unshare_bin;

// Phase 2 stubs (api/phase2 crate; honest 501s).
#[path = "../crates/phase2/src/bin/voice_tts.rs"]
mod voice_tts_bin;
#[path = "../crates/phase2/src/bin/calls_place.rs"]
mod calls_place_bin;

// Schedules (api/schedules crate).
#[path = "../crates/schedules/src/bin/schedules_list.rs"]
mod schedules_list_bin;
#[path = "../crates/schedules/src/bin/schedules_create.rs"]
mod schedules_create_bin;
#[path = "../crates/schedules/src/bin/schedules_enable.rs"]
mod schedules_enable_bin;
#[path = "../crates/schedules/src/bin/schedules_disable.rs"]
mod schedules_disable_bin;
#[path = "../crates/schedules/src/bin/schedules_stop.rs"]
mod schedules_stop_bin;
#[path = "../crates/schedules/src/bin/schedules_run.rs"]
mod schedules_run_bin;

// Swarm live thread feed (crates/swarm crate).
#[path = "../crates/swarm/src/bin/swarm_thread.rs"]
mod swarm_thread_bin;

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

fn json_response(status: u16, body: &str) -> Response<ResponseBody> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(ResponseBody::from(body.to_string()))
        .expect("dispatcher error response must build")
}

/// The approvals crate's handlers return `Response<serde_json::Value>`
/// (the `service_fn` overload that serializes a JSON value), not
/// `Response<ResponseBody>` like every other crate. Adapt at the
/// dispatcher boundary so the crate itself is untouched: serialize the
/// value body to JSON and rebuild the response with the same status
/// and headers.
fn value_response(resp: Response<serde_json::Value>) -> Result<Response<ResponseBody>, Error> {
    let (parts, body) = resp.into_parts();
    let json = serde_json::to_string(&body).map_err(|e| Error::from(e.to_string()))?;
    let mut builder = Response::builder().status(parts.status);
    for (k, v) in parts.headers.iter() {
        builder = builder.header(k, v);
    }
    builder
        .body(ResponseBody::from(json))
        .map_err(Error::from)
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let segs: Vec<&str> = path.trim_matches('/').split('/').collect();
    match segs.as_slice() {
        // Chat and memory.
        ["api", "chat"] => chat_bin::handler(req).await,
        ["api", "chats"] => {
            if method == Method::GET {
                chats_list_bin::handler(req).await
            } else if method == Method::POST {
                chats_create_bin::handler(req).await
            } else {
                Ok(json_response(405, r#"{"error":"method not allowed"}"#))
            }
        }
        ["api", "chats", _, "archive"] => chats_archive_bin::handler(req).await,
        ["api", "chats", _, "unarchive"] => chats_unarchive_bin::handler(req).await,
        ["api", "chats", _] => chats_delete_bin::handler(req).await,
        ["api", "memory"] => {
            if method == Method::GET {
                memory_list_bin::handler(req).await
            } else if method == Method::POST {
                memory_create_bin::handler(req).await
            } else {
                Ok(json_response(405, r#"{"error":"method not allowed"}"#))
            }
        }
        // Goals.
        ["api", "goals"] => goals_bin::handler(req).await,
        ["api", "goals", _, "entries"] => goal_entries_bin::handler(req).await,
        ["api", "goals", _, "complete"] => goal_complete_bin::handler(req).await,
        // Schedules.
        ["api", "schedules"] => {
            if method == Method::GET {
                schedules_list_bin::handler(req).await
            } else if method == Method::POST {
                schedules_create_bin::handler(req).await
            } else {
                Ok(json_response(405, r#"{"error":"method not allowed"}"#))
            }
        }
        ["api", "schedules", _, "enable"] => schedules_enable_bin::handler(req).await,
        ["api", "schedules", _, "disable"] => schedules_disable_bin::handler(req).await,
        ["api", "schedules", _, "stop"] => schedules_stop_bin::handler(req).await,
        ["api", "schedules", _, "run"] => schedules_run_bin::handler(req).await,
        // Approvals and activity.
        ["api", "approvals"] => value_response(approvals_bin::handler(req).await?),
        ["api", "approvals", _, "decide"] => value_response(decide_bin::handler(req).await?),
        ["api", "activity"] => value_response(activity_bin::handler(req).await?),
        // Library and artifacts.
        ["api", "library"] => library_bin::handler(req).await,
        ["api", "files", "upload"] => upload_bin::handler(req).await,
        ["api", "artifacts", _, "share"] => share_bin::handler(req).await,
        ["api", "artifacts", _, "unshare"] => unshare_bin::handler(req).await,
        // Feed, ideas, settings.
        ["api", "feed"] => feed_bin::handler(req).await,
        ["api", "feed", "brief"] => feed_brief_bin::handler(req).await,
        ["api", "ideas"] => ideas_bin::handler(req).await,
        ["api", "ideas", _, "build"] => ideas_build_bin::handler(req).await,
        ["api", "settings"] => settings_bin::handler(req).await,
        // Swarm live thread feed.
        ["api", "swarm", "thread"] => swarm_thread_bin::handler(req).await,
        // Phase 2 stubs.
        ["api", "voice", "tts"] => voice_tts_bin::handler(req).await,
        ["api", "calls", "place"] => calls_place_bin::handler(req).await,
        // Anything else under /api is not a route.
        _ => Ok(json_response(404, r#"{"error":"not found"}"#)),
    }
}
