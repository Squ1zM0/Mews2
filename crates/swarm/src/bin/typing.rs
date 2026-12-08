//! POST /api/typing — record one member's typing signal.
//!
//! A member's harness POSTs `{"member": "<name>"}` when composing
//! starts, and repeats the heartbeat while composing continues. The
//! signal is stored in Supabase (`swarm_typing`, migration 020) and
//! is live for 15 seconds after its last heartbeat; GET
//! /api/swarm-thread includes the live typists server-side, and the
//! /swarm page shows "X is typing" for each of them.
//!
//! The 5-second minimum hold is harness-side: the harness holds the
//! signal for at least 5 seconds before filing the entry. This route
//! only records heartbeats; it never delays anything.
//!
//! The endpoint is unauthenticated, like the pool: a typing signal is
//! display-only, carries no authority, and expires on its own. A
//! spoofed "X is typing" is visible for at most one TTL and proves
//! nothing. Member names are validated (1-64 chars, letters, digits,
//! spaces, hyphens, underscores) and anything else is a 400.
//!
//! Until the Supabase env vars are set, the route answers 503
//! `typing_not_configured`. Until migration 020 is applied, it
//! answers 502 with the Supabase error. Either way the feed keeps
//! serving entries with `typists: []` — typing is additive, never a
//! reason for the live chat to go down.

use http::Method;
use http_body_util::BodyExt;
use mews2_swarm::typing::{valid_member, TypingStore, TYPING_TTL_SECS};
use serde::Deserialize;
use serde_json::json;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

fn json_response(status: u16, body: &str) -> Response<ResponseBody> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .header("cache-control", "no-store")
        .body(ResponseBody::from(body.to_string()))
        .expect("typing response must build")
}

pub async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    if req.method() != Method::POST {
        return Ok(json_response(
            405,
            r#"{"error":"method_not_allowed","detail":"Only POST is accepted on this route."}"#,
        ));
    }
    #[derive(Deserialize)]
    struct TypingBody {
        member: Option<String>,
    }
    let bytes = req
        .into_body()
        .collect()
        .await
        .map_err(|e| Error::from(format!("could not read request body: {e}")))?
        .to_bytes();
    if bytes.is_empty() {
        return Ok(json_response(
            400,
            r#"{"error":"bad_request","detail":"Empty request body; send {\"member\": \"<name>\"}."}"#,
        ));
    }
    let body: TypingBody = match serde_json::from_slice(&bytes) {
        Ok(b) => b,
        Err(_) => {
            return Ok(json_response(
                400,
                r#"{"error":"bad_request","detail":"Request body was not JSON with a member name."}"#,
            ));
        }
    };
    let member = match body.member {
        Some(m) if valid_member(&m) => m.trim().to_string(),
        _ => {
            return Ok(json_response(
                400,
                r#"{"error":"bad_request","detail":"member must be 1-64 chars: letters, digits, spaces, hyphens, underscores."}"#,
            ));
        }
    };
    let store = match TypingStore::from_env() {
        Ok(s) => s,
        Err(_) => {
            return Ok(json_response(
                503,
                &json!({
                    "error": "typing_not_configured",
                    "detail": "The typing signal store is not configured yet: SUPABASE_URL and SUPABASE_SERVICE_ROLE_KEY are not set on the server."
                })
                .to_string(),
            ));
        }
    };
    match store.record(&member).await {
        Ok(()) => Ok(json_response(
            200,
            &json!({
                "ok": true,
                "member": member,
                "expires_in": TYPING_TTL_SECS,
            })
            .to_string(),
        )),
        Err(detail) => Ok(json_response(
            502,
            &json!({
                "error": "typing_store_failed",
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
