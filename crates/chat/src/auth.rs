//! Supabase Auth session handling.
//! The user_id is NEVER taken from the request body. It comes only from
//! the verified JWT: the handler sends the Bearer token to Supabase Auth
//! GET /auth/v1/user and uses the returned user id. RLS then enforces
//! ownership on every PostgREST call made with that same token.

use crate::errors::ApiError;
use vercel_runtime::Request;

/// A verified session: the user's Supabase Auth id and their JWT.
#[derive(Debug, Clone)]
pub struct Session {
    pub user_id: String,
    pub jwt: String,
}

/// Extract the Bearer token from the request and verify it with Supabase.
/// Returns 401 when the token is missing or Supabase rejects it.
pub async fn require_session(req: &Request) -> Result<Session, ApiError> {
    let auth_header = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::Unauthorized("missing Authorization header".to_string()))?;
    let jwt = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| ApiError::Unauthorized("Authorization header must be a Bearer token".to_string()))?
        .trim()
        .to_string();
    if jwt.is_empty() {
        return Err(ApiError::Unauthorized("empty Bearer token".to_string()));
    }
    verify_jwt(&jwt).await
}

async fn verify_jwt(jwt: &str) -> Result<Session, ApiError> {
    let supabase_url = std::env::var("SUPABASE_URL")
        .map_err(|_| ApiError::Internal("SUPABASE_URL is not set".to_string()))?;
    let anon_key = std::env::var("SUPABASE_ANON_KEY")
        .map_err(|_| ApiError::Internal("SUPABASE_ANON_KEY is not set".to_string()))?;
    let client = reqwest::Client::new();
    let resp = client
        .get(format!("{}/auth/v1/user", supabase_url.trim_end_matches('/')))
        .header("apikey", anon_key)
        .header("Authorization", format!("Bearer {}", jwt))
        .send()
        .await?;
    if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err(ApiError::Unauthorized("invalid or expired session".to_string()));
    }
    if !resp.status().is_success() {
        return Err(ApiError::Upstream(format!(
            "Supabase Auth rejected the session: HTTP {}",
            resp.status()
        )));
    }
    let body: serde_json::Value = resp.json().await?;
    let user_id = body
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ApiError::Upstream("Supabase Auth response has no user id".to_string()))?
        .to_string();
    Ok(Session {
        user_id,
        jwt: jwt.to_string(),
    })
}
