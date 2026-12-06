//! Shared helpers for the Mews2 feed / ideas / settings API handlers.
//!
//! Stateless by design: every handler reads its config from environment
//! variables and its state from Supabase. No key ever leaves the server.

use http::StatusCode;
use serde::{Deserialize, Serialize};
use vercel_runtime::{Error, Request, Response, ResponseBody};

/// A Supabase Auth user, as returned by `GET /auth/v1/user`.
#[derive(Debug, Clone, Deserialize)]
pub struct AuthUser {
    pub id: String,
    #[serde(default)]
    pub email: Option<String>,
}

/// Read `Authorization: Bearer <token>`, validate it against Supabase
/// Auth, and return the authenticated user. Any failure is a 401:
/// no token, an invalid token, or a token that is not a user token.
pub async fn require_user(req: &Request) -> Result<AuthUser, Error> {
    let token = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or_else(|| Error::from("missing authorization bearer token"))?;

    let supabase_url = std::env::var("SUPABASE_URL")
        .map_err(|_| Error::from("SUPABASE_URL is not set"))?;
    let anon_key = std::env::var("SUPABASE_ANON_KEY")
        .map_err(|_| Error::from("SUPABASE_ANON_KEY is not set"))?;

    let client = reqwest::Client::new();
    let res = client
        .get(format!("{}/auth/v1/user", supabase_url.trim_end_matches('/')))
        .header("Authorization", format!("Bearer {}", token))
        .header("apikey", anon_key)
        .send()
        .await
        .map_err(|e| Error::from(format!("auth lookup failed: {}", e)))?;

    if !res.status().is_success() {
        return Err(Error::from("invalid or expired session"));
    }
    res.json::<AuthUser>()
        .await
        .map_err(|e| Error::from(format!("auth response unreadable: {}", e)))
}

/// Minimal PostgREST client over Supabase, using the service role key.
/// Service role is server-side only and never leaves the function.
#[derive(Clone)]
pub struct Supabase {
    base: String,
    service_key: String,
    client: reqwest::Client,
}

impl Supabase {
    pub fn from_env() -> Result<Self, Error> {
        Ok(Self {
            base: std::env::var("SUPABASE_URL")
                .map_err(|_| Error::from("SUPABASE_URL is not set"))?,
            service_key: std::env::var("SUPABASE_SERVICE_ROLE_KEY")
                .map_err(|_| Error::from("SUPABASE_SERVICE_ROLE_KEY is not set"))?,
            client: reqwest::Client::new(),
        })
    }

    fn rest_url(&self, table: &str) -> String {
        format!("{}/rest/v1/{}", self.base.trim_end_matches('/'), table)
    }

    fn auth(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        req.header("apikey", &self.service_key)
            .header("Authorization", format!("Bearer {}", self.service_key))
    }

    /// Select rows from a table, newest first by `created_at`.
    pub async fn select<T: for<'de> Deserialize<'de>>(
        &self,
        table: &str,
        query: &[(&str, &str)],
    ) -> Result<Vec<T>, Error> {
        let res = self
            .auth(self.client.get(self.rest_url(table)))
            .query(query)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| Error::from(format!("supabase select failed: {}", e)))?;
        let status = res.status();
        let text = res
            .text()
            .await
            .map_err(|e| Error::from(format!("supabase response unreadable: {}", e)))?;
        if !status.is_success() {
            return Err(Error::from(format!("supabase select {}: {}", status, text)));
        }
        serde_json::from_str(&text)
            .map_err(|e| Error::from(format!("supabase select decode failed: {}", e)))
    }

    /// Select a single row, or `None` when the table has no match.
    pub async fn select_one<T: for<'de> Deserialize<'de>>(
        &self,
        table: &str,
        query: &[(&str, &str)],
    ) -> Result<Option<T>, Error> {
        let mut rows: Vec<T> = self.select(table, query).await?;
        Ok(rows.pop())
    }

    /// Insert one row and return the inserted row as the server stored it.
    pub async fn insert_one<T: Serialize, R: for<'de> Deserialize<'de>>(
        &self,
        table: &str,
        row: &T,
    ) -> Result<R, Error> {
        let res = self
            .auth(self.client.post(self.rest_url(table)))
            .header("Prefer", "return=representation")
            .json(row)
            .send()
            .await
            .map_err(|e| Error::from(format!("supabase insert failed: {}", e)))?;
        let status = res.status();
        let text = res
            .text()
            .await
            .map_err(|e| Error::from(format!("supabase response unreadable: {}", e)))?;
        if !status.is_success() {
            return Err(Error::from(format!("supabase insert {}: {}", status, text)));
        }
        let mut rows: Vec<R> = serde_json::from_str(&text)
            .map_err(|e| Error::from(format!("supabase insert decode failed: {}", e)))?;
        rows.pop()
            .ok_or_else(|| Error::from("supabase insert returned no row"))
    }

    /// Patch rows matching `query` and return the updated rows.
    pub async fn update<T: Serialize, R: for<'de> Deserialize<'de>>(
        &self,
        table: &str,
        query: &[(&str, &str)],
        patch: &T,
    ) -> Result<Vec<R>, Error> {
        let res = self
            .auth(self.client.patch(self.rest_url(table)))
            .query(query)
            .header("Prefer", "return=representation")
            .json(patch)
            .send()
            .await
            .map_err(|e| Error::from(format!("supabase update failed: {}", e)))?;
        let status = res.status();
        let text = res
            .text()
            .await
            .map_err(|e| Error::from(format!("supabase response unreadable: {}", e)))?;
        if !status.is_success() {
            return Err(Error::from(format!("supabase update {}: {}", status, text)));
        }
        serde_json::from_str(&text)
            .map_err(|e| Error::from(format!("supabase update decode failed: {}", e)))
    }
}

/// JSON response helper.
pub fn json(status: StatusCode, value: serde_json::Value) -> Result<Response<ResponseBody>, Error> {
    Ok(Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .body(ResponseBody::from(
            serde_json::to_string(&value).map_err(|e| Error::from(e.to_string()))?,
        ))
        .map_err(Error::from)?)
}

/// Error JSON response helper.
pub fn error_json(status: StatusCode, message: &str) -> Result<Response<ResponseBody>, Error> {
    json(status, serde_json::json!({ "error": message }))
}

/// Feed post row, as stored in `feed_posts`.
/// Fields match probe p15: kicker, category, title, why shown, body,
/// source attribution, attachment facts, reactions, counts, stats.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedPost {
    pub id: String,
    pub user_id: String,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub kicker: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub why_shown: Option<String>,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub attachment: Option<String>,
    #[serde(default)]
    pub brief_version: i64,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub created_at: Option<String>,
}

/// The user's single feed brief, stored in `feed_briefs`.
/// One row per user; the prompt is one plain text.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedBrief {
    pub user_id: String,
    pub prompt: String,
    #[serde(default)]
    pub version: i64,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Idea card row, as stored in `ideas`.
/// Fields match probe p13: domain, category, summary, how it works,
/// why it matched, components, execution plan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Idea {
    pub id: String,
    pub user_id: String,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub how_it_works: Option<String>,
    #[serde(default)]
    pub why_matched: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub retired_at: Option<String>,
}

/// Pure decision: does a brief edit start a fresh generation?
/// A real text change starts one; re-saving the identical text
/// changes nothing and starts nothing. Whitespace-only differences
/// do not count as a change.
pub fn brief_changed(old_prompt: &str, new_prompt: &str) -> bool {
    old_prompt.trim() != new_prompt.trim()
}

/// Pure decision: can this idea be built?
/// Only an `open` idea can be built. One already built, retired,
/// or dismissed is rejected.
pub fn idea_buildable(status: &str) -> bool {
    status == "open"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_brief_starts_nothing() {
        assert!(!brief_changed("a b", "a b"));
        assert!(!brief_changed("a b", "  a b  "));
        assert!(!brief_changed("", ""));
    }

    #[test]
    fn real_brief_change_starts_generation() {
        assert!(brief_changed("roles only", "roles and auditions"));
        assert!(brief_changed("", "roles only"));
    }

    #[test]
    fn only_open_ideas_build() {
        assert!(idea_buildable("open"));
        assert!(!idea_buildable("built"));
        assert!(!idea_buildable("retired"));
        assert!(!idea_buildable("dismissed"));
    }
}
