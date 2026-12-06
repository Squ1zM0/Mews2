//! Mews2 approvals and activity API.
//!
//! Routes (see MASTER.xml api_surface):
//!   GET  /api/approvals            list pending and recent approvals, outcome and age
//!   POST /api/approvals/{id}/decide  approve, deny, allow once, allow always
//!   GET  /api/activity            recent actions across chats, schedules, and browser work
//!
//! Built on vercel_runtime 2.x: handlers are `async fn(Request) ->
//! Result<Response<serde_json::Value>, Error>` and run with
//! `run(service_fn(handler))`. `Request` is `hyper::Request<Incoming>`;
//! the body is collected with `http_body_util::BodyExt`.
//!
//! Rules enforced here, from MASTER.xml:
//! - Every route requires a Supabase Auth session (Bearer token, validated
//!   against Supabase Auth /auth/v1/user). No session, no data.
//! - Timeout is a real terminal state, not a denial. A pending approval
//!   whose expires_at has passed is transitioned to `timed_out` the first
//!   time it is read or decided, and the gated action does not run.
//! - A pending approval blocks the action it gates and nothing else.
//! - All state lives in Supabase Postgres. The functions are stateless.
//! - No secrets in code. Keys come from env vars only:
//!   SUPABASE_URL, SUPABASE_ANON_KEY (auth check), SUPABASE_SERVICE_ROLE_KEY
//!   (server-side PostgREST access, never sent to the browser).

pub mod auth;
pub mod store;
pub mod types;

use hyper::{Response, StatusCode};
use serde_json::json;
use vercel_runtime::Error;

/// JSON error response. The `Result` form is what vercel_runtime 2.x
/// handlers return; `Response<serde_json::Value>` implements
/// `IntoFunctionResponse`.
pub fn error(
    status: StatusCode,
    message: &str,
) -> Result<Response<serde_json::Value>, Error> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(json!({ "error": message }))
        .map_err(|e| Box::new(e) as Error)
}

/// JSON success response (HTTP 200).
pub fn ok(value: serde_json::Value) -> Result<Response<serde_json::Value>, Error> {
    Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "application/json")
        .body(value)
        .map_err(|e| Box::new(e) as Error)
}
