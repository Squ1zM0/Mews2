//! POST /api/artifacts/{slug}/unshare — revoke a public link.
//!
//! Unsharing clears `shared` and `share_url` on the artifact row. The
//! public link stops working at once. Revoking reduces exposure, so it
//! needs no approval (MASTER.xml: approvals gate consequential actions
//! that reach outward; taking a link down is the safe direction).
//! The artifact itself, its name, its slug, and its version history are
//! untouched; it can be shared again later, which issues a fresh link.

use mews2_library_api::{
    authenticate, error_response, json_response, path_slug, sb, ApiError,
};
use reqwest::Method;
use serde_json::{json, Value};
use http::StatusCode;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

pub async fn handler(mut req: Request) -> Result<Response<ResponseBody>, Error> {
    let result = handle(&mut req).await;
    match result {
        Ok(resp) => Ok(resp),
        Err(err) => error_response(&err),
    }
}

async fn handle(req: &mut Request) -> Result<Response<ResponseBody>, ApiError> {
    if req.method() != Method::POST {
        return Err(ApiError::new(
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
            "POST only",
        ));
    }
    let slug = path_slug(req.uri().path()).ok_or_else(|| {
        ApiError::bad_request("Expected /api/artifacts/{slug}/unshare")
    })?;
    let ctx = authenticate(req).await?;
    let user_id = &ctx.authed.user_id;

    let rows = sb(
        &ctx,
        Method::GET,
        &format!(
            "artifacts?user_id=eq.{}&slug=eq.{}&select=id,slug,shared,share_url",
            user_id, slug
        ),
        None,
    )
    .await?;
    let artifact = rows
        .as_array()
        .and_then(|a| a.first())
        .cloned()
        .ok_or_else(|| ApiError::not_found(format!("No artifact with slug {}", slug)))?;
    let artifact_id = artifact
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    if !artifact.get("shared").and_then(|v| v.as_bool()).unwrap_or(false) {
        return json_response(
            StatusCode::OK,
            json!({ "shared": false, "slug": slug, "already_unshared": true }),
        )
        .map_err(|e| ApiError::upstream(format!("Response failed: {}", e)));
    }

    sb(
        &ctx,
        Method::PATCH,
        &format!("artifacts?id=eq.{}", artifact_id),
        Some(json!({ "shared": false, "share_url": Value::Null })),
    )
    .await?;

    json_response(
        StatusCode::OK,
        json!({ "shared": false, "slug": slug }),
    )
    .map_err(|e| ApiError::upstream(format!("Response failed: {}", e)))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}
