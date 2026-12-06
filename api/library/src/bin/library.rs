//! GET /api/library — list the user's files and artifacts.
//!
//! Query params:
//!   tab=files | media   (default files; media filters to image/ and video/)
//!   q=<text>            optional substring filter on rel_path / name
//!
//! Response items carry the actions the Library UI offers per item:
//! files get pin, share, download, delete; artifacts get share, unshare,
//! download, delete. (MASTER.xml api_surface, data_model tables files
//! and artifacts.)

use mews2_library_api::{
    authenticate, error_response, json_response, sb, ApiError,
};
use reqwest::Method;
use serde_json::{json, Value};
use http::StatusCode;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

fn query_param(req: &Request, key: &str) -> Option<String> {
    req.uri()
        .query()
        .and_then(|q| {
            url::form_urlencoded::parse(q.as_bytes())
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.into_owned())
        })
}

pub async fn handler(mut req: Request) -> Result<Response<ResponseBody>, Error> {
    let result = handle(&mut req).await;
    match result {
        Ok(resp) => Ok(resp),
        Err(err) => error_response(&err),
    }
}

async fn handle(req: &mut Request) -> Result<Response<ResponseBody>, ApiError> {
    if req.method() != Method::GET {
        return Err(ApiError::new(
            StatusCode::METHOD_NOT_ALLOWED,
            "method_not_allowed",
            "GET only",
        ));
    }
    let ctx = authenticate(req).await?;
    let tab = query_param(req, "tab").unwrap_or_else(|| "files".to_string());
    let q = query_param(req, "q").unwrap_or_default();
    let user_id = &ctx.authed.user_id;

    // Files: trashed rows are hidden (trashed_at is null). Media tab keeps
    // only image/ and video/ mime types. `q` filters on rel_path.
    let mut files_path = format!(
        "files?user_id=eq.{}&trashed_at=is.null&select=id,rel_path,kind,size,mime,created_at&order=created_at.desc&limit=100",
        user_id
    );
    if tab == "media" {
        files_path.push_str("&mime=like.image/*");
    }
    if !q.is_empty() {
        files_path.push_str(&format!("&rel_path=ilike.*{}*", q.replace('*', "")));
    }
    let files = sb(&ctx, Method::GET, &files_path, None).await?;
    let mut file_items: Vec<Value> = Vec::new();
    if let Value::Array(rows) = files {
        for row in rows {
            let mime = row.get("mime").and_then(|v| v.as_str()).unwrap_or("");
            if tab == "media" && !(mime.starts_with("image/") || mime.starts_with("video/")) {
                continue;
            }
            file_items.push(json!({
                "id": row.get("id"),
                "rel_path": row.get("rel_path"),
                "kind": row.get("kind"),
                "size": row.get("size"),
                "mime": row.get("mime"),
                "created_at": row.get("created_at"),
                "actions": ["pin", "share", "download", "delete"],
            }));
        }
    }

    // Artifacts: name, kind, share state. Name filter applies to `q`.
    let mut art_path = format!(
        "artifacts?user_id=eq.{}&select=id,slug,name,kind,shared,share_url,created_at,updated_at&order=updated_at.desc&limit=100",
        user_id
    );
    if !q.is_empty() {
        art_path.push_str(&format!("&name=ilike.*{}*", q.replace('*', "")));
    }
    let artifacts = sb(&ctx, Method::GET, &art_path, None).await?;
    let mut artifact_items: Vec<Value> = Vec::new();
    if let Value::Array(rows) = artifacts {
        for row in rows {
            artifact_items.push(json!({
                "id": row.get("id"),
                "slug": row.get("slug"),
                "name": row.get("name"),
                "kind": row.get("kind"),
                "shared": row.get("shared"),
                "share_url": row.get("share_url"),
                "created_at": row.get("created_at"),
                "updated_at": row.get("updated_at"),
                "actions": ["share", "unshare", "download", "delete"],
            }));
        }
    }

    json_response(
        StatusCode::OK,
        json!({
            "tab": tab,
            "files": file_items,
            "artifacts": artifact_items,
            "counts": { "files": file_items.len(), "artifacts": artifact_items.len() },
        }),
    )
    .map_err(|e| ApiError::upstream(format!("Response failed: {}", e)))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}
