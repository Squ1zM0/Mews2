//! Shared helpers for the Mews2 Phase 2 stubs.
//!
//! MASTER.xml, api_surface and architecture: voice and calls are NOT Phase 1.
//! Nemotron is text only. Voice needs a separate STT/TTS provider and calls
//! need a telephony provider, both budgeted against 40 RPM and both Phase 2
//! at the earliest. These stubs exist so the routes are present, guarded,
//! and honest about what they do not do yet.
//!
//! API notes, verified against the vercel_runtime 2.0.0 source
//! (docs.rs/crate/vercel_runtime/2.0.0/source/src/lib.rs):
//!   - `Response` is `hyper::Response`, re-exported by vercel_runtime.
//!   - There is no `Body` type. The response body type is `ResponseBody`,
//!     built with `ResponseBody::from(String)` or `ResponseBody::from(&str)`.
//!   - Handlers return `Result<Response<ResponseBody>, Error>`.
//!   - `run(service_fn(handler))` is the entry point; `service_fn` accepts
//!     a plain `Fn(Request) -> Fut` handler.

use http::StatusCode;
use serde_json::json;
use vercel_runtime::{Request, Response, ResponseBody};

/// Require a Supabase Auth session on every route.
///
/// MASTER.xml rule: every route requires a Supabase Auth session. The client
/// sends its session as `Authorization: Bearer <supabase JWT>`. This stub
/// enforces presence of the header; full JWT verification against the
/// Supabase project's JWKS belongs in the real Phase 2 implementation and
/// in the Phase 1 auth work, not in a stub. No route ever works without a
/// session, not even one that only returns "not implemented".
pub fn require_auth(req: &Request) -> Result<(), Response<ResponseBody>> {
    let authorized = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim_start().to_ascii_lowercase().starts_with("bearer "))
        .unwrap_or(false);
    if authorized {
        Ok(())
    } else {
        Err(json_response(
            StatusCode::UNAUTHORIZED,
            json!({
                "error": "unauthorized",
                "detail": "A Supabase Auth session is required for every route."
            }),
        ))
    }
}

/// Require the POST method. The Phase 2 stubs accept nothing else.
pub fn require_post(req: &Request) -> Result<(), Response<ResponseBody>> {
    if req.method().as_str() == "POST" {
        Ok(())
    } else {
        Err(json_response(
            StatusCode::METHOD_NOT_ALLOWED,
            json!({
                "error": "method_not_allowed",
                "detail": "Only POST is accepted on this route."
            }),
        ))
    }
}

/// The stub response: 501 Not Implemented, with a plain reason and the
/// phase that owns the real work. A 501 is honest here; a 404 would pretend
/// the route does not exist, and a 200 would pretend the work happened.
pub fn not_implemented(feature: &str, detail: &str) -> Response<ResponseBody> {
    json_response(
        StatusCode::NOT_IMPLEMENTED,
        json!({
            "error": "not_implemented",
            "feature": feature,
            "phase": "Phase 2",
            "detail": detail
        }),
    )
}

/// Build a JSON response. The builder calls below use only static ASCII
/// header values, so the builder cannot fail in practice; unwrap matches
/// what vercel_runtime itself does for its own responses.
fn json_response(status: StatusCode, value: serde_json::Value) -> Response<ResponseBody> {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(ResponseBody::from(value.to_string()))
        .unwrap()
}
