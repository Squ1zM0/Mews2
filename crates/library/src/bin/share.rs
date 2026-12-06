//! POST /api/artifacts/{slug}/share — publish a web artifact.
//!
//! Sharing requires an approval (MASTER.xml api_surface, probe c47: the
//! approval card is the gate, nothing consequential happens until the user
//! says yes). Flow:
//!   1. Caller posts with no approval_id, or with one that is not approved:
//!      a pending approval row is created and the route answers 409 with
//!      { approval_required: true, approval_id }. The client shows the
//!      approval card; the user taps Allow.
//!   2. Caller re-posts with the approved approval_id: the artifact is
//!      marked shared and a public link is issued. The link shows the
//!      version last shared; later edits reach visitors only on re-share.
//!   3. Sharing also prunes artifact versions to the newest 10.
//!
//! The share URL keeps the slug, so the link is stable across re-shares.

use mews2_library_api::{
    authenticate, error_response, json_response, path_slug, prune_artifact_versions,
    read_json_body, sb, share_url, ApiError,
};
use reqwest::Method;
use serde_json::{json, Value};
use uuid::Uuid;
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
        ApiError::bad_request("Expected /api/artifacts/{slug}/share")
    })?;
    let ctx = authenticate(req).await?;
    let body = read_json_body(req).await?;
    let user_id = &ctx.authed.user_id;

    let rows = sb(
        &ctx,
        Method::GET,
        &format!(
            "artifacts?user_id=eq.{}&slug=eq.{}&select=id,slug,name,kind,shared,share_url",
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

    // Already shared: idempotent, return the live link.
    if artifact.get("shared").and_then(|v| v.as_bool()).unwrap_or(false) {
        return json_response(
            StatusCode::OK,
            json!({
                "shared": true,
                "slug": slug,
                "share_url": artifact.get("share_url"),
                "already_shared": true,
            }),
        )
        .map_err(|e| ApiError::upstream(format!("Response failed: {}", e)));
    }

    // Approval gate: an approved approval for this exact action and target.
    let approval_id = body.get("approval_id").and_then(|v| v.as_str());
    let approved = match approval_id {
        Some(id) => {
            let found = sb(
                &ctx,
                Method::GET,
                &format!(
                    "approvals?id=eq.{}&user_id=eq.{}&select=status,action,target",
                    id, user_id
                ),
                None,
            )
            .await?;
            found
                .as_array()
                .and_then(|a| a.first())
                .map(|a| {
                    a.get("status").and_then(|v| v.as_str()) == Some("approved")
                        && a.get("action").and_then(|v| v.as_str())
                            == Some("share artifact")
                        && a.get("target").and_then(|v| v.as_str()) == Some(slug.as_str())
                })
                .unwrap_or(false)
        }
        None => false,
    };
    if !approved {
        // No approved approval: open one and tell the client to show the card.
        let created = sb(
            &ctx,
            Method::POST,
            "approvals",
            Some(json!({
                "user_id": user_id,
                "action": "share artifact",
                "target": slug,
                "status": "pending",
            })),
        )
        .await?;
        let new_id = created
            .as_array()
            .and_then(|a| a.first())
            .and_then(|r| r.get("id"))
            .cloned()
            .unwrap_or(Value::Null);
        return json_response(
            StatusCode::CONFLICT,
            json!({
                "approval_required": true,
                "approval_id": new_id,
                "action": "share artifact",
                "target": slug,
                "message": "Sharing needs approval. Approve, then call again with approval_id.",
            }),
        )
        .map_err(|e| ApiError::upstream(format!("Response failed: {}", e)));
    }

    // Approved: issue the public link and mark the artifact shared.
    let token = Uuid::new_v4().to_string();
    let url = share_url(&slug, &token);
    sb(
        &ctx,
        Method::PATCH,
        &format!("artifacts?id=eq.{}", artifact_id),
        Some(json!({ "shared": true, "share_url": url })),
    )
    .await?;

    // Sharing is also a version checkpoint: only the newest 10 survive.
    prune_artifact_versions(&ctx, &artifact_id).await;

    json_response(
        StatusCode::OK,
        json!({ "shared": true, "slug": slug, "share_url": url }),
    )
    .map_err(|e| ApiError::upstream(format!("Response failed: {}", e)))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}
