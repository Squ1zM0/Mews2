//! POST /api/files/upload — upload a file to Supabase Storage.
//!
//! Request JSON body:
//!   { "filename": "take-1.wav", "mime": "audio/wav",
//!     "content_base64": "...", "kind": "chat upload" }
//!
//! `kind` is one of: chat upload, generated, artifact, space (data_model
//! table files). The object lands at `<user_id>/<kind>/<filename>` in the
//! `files` bucket, and a row is written to the `files` table. Returns the
//! rel_path the rest of the app uses to refer to the file.
//!
//! Uploads are capped at 25 MB decoded. Filenames may not contain a path.

use mews2_library_api::{
    authenticate, decode_upload_b64, error_response, json_response, read_json_body, sb,
    sb_storage_upload, valid_filename, ApiError,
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
    let ctx = authenticate(req).await?;
    let body = read_json_body(req).await?;

    let filename = body
        .get("filename")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::bad_request("filename is required"))?;
    if !valid_filename(filename) {
        return Err(ApiError::bad_request(
            "filename must name one file, not a path",
        ));
    }
    let mime = body
        .get("mime")
        .and_then(|v| v.as_str())
        .unwrap_or("application/octet-stream");
    let kind = body
        .get("kind")
        .and_then(|v| v.as_str())
        .unwrap_or("chat upload");
    const KINDS: [&str; 4] = ["chat upload", "generated", "artifact", "space"];
    if !KINDS.contains(&kind) {
        return Err(ApiError::bad_request(
            "kind must be one of: chat upload, generated, artifact, space",
        ));
    }
    let content_b64 = body
        .get("content_base64")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::bad_request("content_base64 is required"))?;
    let bytes = decode_upload_b64(content_b64)?;
    let size = bytes.len() as i64;

    let rel_path = format!("{}/{}/{}", ctx.authed.user_id, kind.replace(' ', "_"), filename);
    sb_storage_upload(&ctx, "files", &rel_path, mime, bytes).await?;

    let row = sb(
        &ctx,
        Method::POST,
        "files",
        Some(json!({
            "user_id": ctx.authed.user_id,
            "rel_path": rel_path,
            "kind": kind,
            "size": size,
            "mime": mime,
        })),
    )
    .await?;
    let id = row
        .as_array()
        .and_then(|a| a.first())
        .and_then(|r| r.get("id"))
        .cloned()
        .unwrap_or(Value::Null);

    json_response(
        StatusCode::CREATED,
        json!({
            "id": id,
            "rel_path": rel_path,
            "kind": kind,
            "size": size,
            "mime": mime,
        }),
    )
    .map_err(|e| ApiError::upstream(format!("Response failed: {}", e)))
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}
