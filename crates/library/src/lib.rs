//! Shared helpers for the Mews2 Library and Artifacts API routes.
//!
//! Source of truth: ~/workspace/mews2/MASTER.xml, sections `data_model` and
//! `api_surface`. Every route requires a Supabase Auth session. All state
//! lives in Supabase Postgres and Supabase Storage; these handlers are
//! stateless Vercel Functions. No key is ever sent to the browser.

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde_json::{json, Value};
use std::env;
use http::StatusCode;
use vercel_runtime::{Request, Response, ResponseBody};

/// Only the newest 10 artifact versions are kept; older ones are deleted.
/// (MASTER.xml probe p16: house model at v54, v45-v54 kept.)
pub const MAX_VERSIONS: usize = 10;

/// Largest upload this route accepts, decoded bytes (25 MB).
pub const MAX_UPLOAD_BYTES: usize = 25 * 1024 * 1024;

/// Public base URL used to build artifact share links.
pub fn public_base_url() -> String {
    env::var("PUBLIC_BASE_URL").unwrap_or_else(|_| "https://mews2.vercel.app".to_string())
}

/// A request that passed Supabase Auth validation.
pub struct Authed {
    pub user_id: String,
    /// The user's own JWT. It is passed through to PostgREST and Storage so
    /// RLS applies; the service role key is never used here.
    pub token: String,
    pub supabase_url: String,
    pub anon_key: String,
}

pub struct Ctx {
    pub client: reqwest::Client,
    pub authed: Authed,
}

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self { status, code, message: message.into() }
    }
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "unauthorized", msg)
    }
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "bad_request", msg)
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", msg)
    }
    pub fn upstream(msg: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_GATEWAY, "upstream_error", msg)
    }
}

pub fn json_response(status: StatusCode, value: Value) -> Result<Response<ResponseBody>, vercel_runtime::Error> {
    let body = serde_json::to_string(&value).unwrap_or_else(|_| "{}".to_string());
    Ok(Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .body(ResponseBody::from(body))?)
}

pub fn error_response(err: &ApiError) -> Result<Response<ResponseBody>, vercel_runtime::Error> {
    json_response(
        err.status,
        json!({ "error": err.code, "message": err.message }),
    )
}

/// Validate the request's Supabase Auth session.
///
/// The Bearer JWT is validated by asking Supabase Auth for the user it
/// belongs to (`GET /auth/v1/user`). A token that does not resolve to a user
/// is rejected with 401. The user's own JWT is then passed through to
/// PostgREST and Storage so RLS applies to every row and object.
pub async fn authenticate(req: &Request) -> Result<Ctx, ApiError> {
    let supabase_url = env::var("SUPABASE_URL")
        .map_err(|_| ApiError::upstream("SUPABASE_URL is not set"))?;
    let anon_key = env::var("SUPABASE_ANON_KEY")
        .map_err(|_| ApiError::upstream("SUPABASE_ANON_KEY is not set"))?;
    let token = req
        .headers()
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .ok_or_else(|| ApiError::unauthorized("Missing Bearer token"))?
        .to_string();

    let client = reqwest::Client::new();
    let resp = client
        .get(format!("{}/auth/v1/user", supabase_url.trim_end_matches('/')))
        .header("apikey", &anon_key)
        .header("Authorization", format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| ApiError::upstream(format!("Auth lookup failed: {}", e)))?;
    if !resp.status().is_success() {
        return Err(ApiError::unauthorized("Invalid or expired session"));
    }
    let user: Value = resp
        .json()
        .await
        .map_err(|_| ApiError::upstream("Auth returned an unreadable user"))?;
    let user_id = user
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::upstream("Auth user has no id"))?
        .to_string();

    Ok(Ctx { client, authed: Authed { user_id, token, supabase_url, anon_key } })
}

/// Call PostgREST with the user's JWT so RLS applies.
/// `path` is the table plus query string, e.g. `files?user_id=eq.xxx`.
pub async fn sb(
    ctx: &Ctx,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
) -> Result<Value, ApiError> {
    let mut req = ctx
        .client
        .request(
            method,
            format!("{}/rest/v1/{}", ctx.authed.supabase_url.trim_end_matches('/'), path),
        )
        .header("apikey", &ctx.authed.anon_key)
        .header("Authorization", format!("Bearer {}", ctx.authed.token))
        .header("Content-Type", "application/json");
    if matches!(body, Some(_)) {
        req = req.header("Prefer", "return=representation");
    }
    if let Some(b) = body {
        req = req.json(&b);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| ApiError::upstream(format!("Supabase request failed: {}", e)))?;
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|_| ApiError::upstream("Supabase returned an unreadable body"))?;
    if !status.is_success() {
        return Err(ApiError::upstream(format!("Supabase {}: {}", status, text)));
    }
    if text.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(&text).map_err(|_| ApiError::upstream("Supabase returned invalid JSON"))
}

/// Upload raw bytes to Supabase Storage as the authenticated user.
pub async fn sb_storage_upload(
    ctx: &Ctx,
    bucket: &str,
    object_path: &str,
    mime: &str,
    bytes: Vec<u8>,
) -> Result<(), ApiError> {
    let resp = ctx
        .client
        .post(format!(
            "{}/storage/v1/object/{}/{}",
            ctx.authed.supabase_url.trim_end_matches('/'),
            bucket,
            object_path
        ))
        .header("apikey", &ctx.authed.anon_key)
        .header("Authorization", format!("Bearer {}", ctx.authed.token))
        .header("Content-Type", mime)
        .header("x-upsert", "true")
        .body(bytes)
        .send()
        .await
        .map_err(|e| ApiError::upstream(format!("Storage upload failed: {}", e)))?;
    if !resp.status().is_success() {
        let text = resp.text().await.unwrap_or_default();
        return Err(ApiError::upstream(format!("Storage upload rejected: {}", text)));
    }
    Ok(())
}

/// Read a JSON request body. Returns Null for an empty body.
pub async fn read_json_body(req: &mut Request) -> Result<Value, ApiError> {
    use http_body_util::BodyExt;
    let bytes = req
        .body_mut()
        .collect()
        .await
        .map_err(|_| ApiError::bad_request("Could not read request body"))?
        .to_bytes();
    if bytes.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice(&bytes).map_err(|_| ApiError::bad_request("Body is not valid JSON"))
}

/// Extract the `{slug}` segment from a path like `/api/artifacts/<slug>/share`.
pub fn path_slug(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    // ["api", "artifacts", "<slug>", "share" | "unshare"]
    if parts.len() == 4 && parts[0] == "api" && parts[1] == "artifacts" {
        let slug = parts[2];
        if !slug.is_empty() {
            return Some(slug.to_string());
        }
    }
    None
}

/// A filename is safe when it names one file, not a path. Rejects `/`, `\`,
/// `..`, empty names, and names that would escape the user's folder.
pub fn valid_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.contains('/')
        && !name.contains('\\')
        && name != "."
        && name != ".."
        && !name.contains('\0')
}

/// Build the public share URL for an artifact slug and token.
pub fn share_url(slug: &str, token: &str) -> String {
    format!("{}/s/{}/{}", public_base_url(), slug, token)
}

/// Given version ids sorted newest first, return the ids that must be deleted
/// so only the newest MAX_VERSIONS survive.
pub fn versions_to_prune<T: Clone>(newest_first: &[T]) -> Vec<T> {
    if newest_first.len() <= MAX_VERSIONS {
        Vec::new()
    } else {
        newest_first[MAX_VERSIONS..].to_vec()
    }
}

/// Delete artifact versions beyond the newest 10 for one artifact.
///
/// Versions live in `artifact_versions` (artifact_id, version, request,
/// created_at), newest first by created_at. Best effort: a missing table or
/// an empty history is not an error for the caller.
pub async fn prune_artifact_versions(ctx: &Ctx, artifact_id: &str) {
    let rows = sb(
        ctx,
        reqwest::Method::GET,
        &format!(
            "artifact_versions?artifact_id=eq.{}&select=id&order=created_at.desc",
            artifact_id
        ),
        None,
    )
    .await;
    let ids: Vec<String> = match rows {
        Ok(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.get("id").and_then(|i| i.as_str()).map(|s| s.to_string()))
            .collect(),
        _ => return,
    };
    for id in versions_to_prune(&ids) {
        let _ = sb(
            ctx,
            reqwest::Method::DELETE,
            &format!("artifact_versions?id=eq.{}", id),
            None,
        )
        .await;
    }
}

/// Decode a base64 upload body, enforcing the size cap.
pub fn decode_upload_b64(content_b64: &str) -> Result<Vec<u8>, ApiError> {
    let bytes = B64
        .decode(content_b64)
        .map_err(|_| ApiError::bad_request("content_base64 is not valid base64"))?;
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(ApiError::bad_request(format!(
            "Upload exceeds the {} MB limit",
            MAX_UPLOAD_BYTES / (1024 * 1024)
        )));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_extraction() {
        assert_eq!(
            path_slug("/api/artifacts/two-story-house-framing-model/share"),
            Some("two-story-house-framing-model".to_string())
        );
        assert_eq!(
            path_slug("/api/artifacts/my-space/unshare"),
            Some("my-space".to_string())
        );
        assert_eq!(path_slug("/api/library"), None);
        assert_eq!(path_slug("/api/artifacts//share"), None);
        assert_eq!(path_slug("/api/artifacts/only-slug"), None);
    }

    #[test]
    fn filename_validation() {
        assert!(valid_filename("take-1.wav"));
        assert!(valid_filename("My File (final).mp3"));
        assert!(!valid_filename(""));
        assert!(!valid_filename("../escape.wav"));
        assert!(!valid_filename("sub/dir.wav"));
        assert!(!valid_filename("..\\escape.wav"));
        assert!(!valid_filename("."));
        assert!(!valid_filename(".."));
    }

    #[test]
    fn prune_keeps_newest_ten() {
        let twelve: Vec<u32> = (1..=12).rev().collect(); // newest first: 12..1
        assert_eq!(versions_to_prune(&twelve), vec![2, 1]);
        let ten: Vec<u32> = (1..=10).rev().collect();
        assert!(versions_to_prune(&ten).is_empty());
        let three: Vec<u32> = vec![3, 2, 1];
        assert!(versions_to_prune(&three).is_empty());
    }

    #[test]
    fn share_url_format() {
        let url = share_url("my-space", "tok123");
        assert!(url.starts_with("https://mews2.vercel.app/s/my-space/tok123"));
    }

    #[test]
    fn upload_size_cap() {
        let big = B64.encode(vec![0u8; MAX_UPLOAD_BYTES + 1]);
        assert!(decode_upload_b64(&big).is_err());
        let small = B64.encode(b"hello");
        assert_eq!(decode_upload_b64(&small).unwrap(), b"hello");
    }
}
