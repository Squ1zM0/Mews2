//! Supabase Auth session validation.
//!
//! Every route requires a session. The client sends
//! `Authorization: Bearer <supabase access token>`. The token is validated
//! server-side against Supabase Auth `GET /auth/v1/user` using the anon key.
//! The returned user id is the owner for every query that follows, and RLS
//! on every table enforces the same boundary a second time.

use serde::Deserialize;
use vercel_runtime::Request;

#[derive(Debug, Deserialize)]
struct AuthUser {
    id: String,
}

pub struct Session {
    pub user_id: String,
}

fn env(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|_| format!("missing env var {name}"))
}

/// Validate the Bearer token on the request. Returns the session (user id)
/// or a human-readable error string.
pub async fn require_session(req: &Request) -> Result<Session, String> {
    let token = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| "missing Authorization Bearer token".to_string())?;

    let url = env("SUPABASE_URL")?;
    let anon_key = env("SUPABASE_ANON_KEY")?;

    let client = reqwest::Client::new();
    let resp = client
        .get(format!("{url}/auth/v1/user"))
        .header("apikey", &anon_key)
        .header("authorization", format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("auth check failed: {e}"))?;

    if !resp.status().is_success() {
        return Err("invalid or expired session".to_string());
    }

    let user: AuthUser = resp
        .json()
        .await
        .map_err(|e| format!("auth response unreadable: {e}"))?;

    Ok(Session { user_id: user.id })
}
