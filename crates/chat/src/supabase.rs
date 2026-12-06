//! Minimal PostgREST client for Supabase.
//! Every call sends the user's own JWT as the Bearer token, plus the anon
//! key as `apikey`, so the RLS policies in the migrations enforce that a
//! user can only read or write their own rows. The service role key is
//! never used here and never leaves the server.

use crate::auth::Session;
use crate::errors::ApiError;

#[derive(Debug, Clone)]
pub struct Supabase {
    base_url: String,
    anon_key: String,
    jwt: String,
}

impl Supabase {
    /// Build a client bound to one verified user session.
    pub fn for_session(session: &Session) -> Result<Self, ApiError> {
        let base_url = std::env::var("SUPABASE_URL")
            .map_err(|_| ApiError::Internal("SUPABASE_URL is not set".to_string()))?;
        let anon_key = std::env::var("SUPABASE_ANON_KEY")
            .map_err(|_| ApiError::Internal("SUPABASE_ANON_KEY is not set".to_string()))?;
        Ok(Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            anon_key,
            jwt: session.jwt.clone(),
        })
    }

    fn client(&self) -> reqwest::Client {
        reqwest::Client::new()
    }

    fn rest_url(&self, table: &str) -> String {
        format!("{}/rest/v1/{}", self.base_url, table)
    }

    /// GET one table with PostgREST query params. Returns the JSON array.
    pub async fn select(
        &self,
        table: &str,
        params: &[(&str, &str)],
    ) -> Result<serde_json::Value, ApiError> {
        let resp = self
            .client()
            .get(self.rest_url(table))
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.jwt))
            .query(params)
            .send()
            .await?;
        Self::json_or_error(resp).await
    }

    /// GET a single row by `id = eq.<id>`. Returns None when absent.
    pub async fn select_one_by_id(
        &self,
        table: &str,
        id: &str,
        columns: &str,
    ) -> Result<Option<serde_json::Value>, ApiError> {
        let rows = self
            .select(table, &[("select", columns), ("id", &format!("eq.{}", id))])
            .await?;
        let arr = rows.as_array().cloned().unwrap_or_default();
        Ok(arr.into_iter().next())
    }

    /// POST a row. Returns the created row (`Prefer: return=representation`).
    pub async fn insert(
        &self,
        table: &str,
        row: &serde_json::Value,
    ) -> Result<serde_json::Value, ApiError> {
        let resp = self
            .client()
            .post(self.rest_url(table))
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.jwt))
            .header("Prefer", "return=representation")
            .json(row)
            .send()
            .await?;
        Self::json_or_error(resp).await
    }

    /// PATCH rows matching `column = eq.<value>`. Returns the updated rows.
    pub async fn update(
        &self,
        table: &str,
        match_column: &str,
        match_value: &str,
        patch: &serde_json::Value,
    ) -> Result<serde_json::Value, ApiError> {
        let resp = self
            .client()
            .patch(self.rest_url(table))
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.jwt))
            .header("Prefer", "return=representation")
            .query(&[(match_column, format!("eq.{}", match_value))])
            .json(patch)
            .send()
            .await?;
        Self::json_or_error(resp).await
    }

    /// DELETE rows matching `column = eq.<value>`. Returns the deleted rows.
    pub async fn delete(
        &self,
        table: &str,
        match_column: &str,
        match_value: &str,
    ) -> Result<serde_json::Value, ApiError> {
        let resp = self
            .client()
            .delete(self.rest_url(table))
            .header("apikey", &self.anon_key)
            .header("Authorization", format!("Bearer {}", self.jwt))
            .header("Prefer", "return=representation")
            .query(&[(match_column, format!("eq.{}", match_value))])
            .send()
            .await?;
        Self::json_or_error(resp).await
    }

    async fn json_or_error(resp: reqwest::Response) -> Result<serde_json::Value, ApiError> {
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(ApiError::Upstream(format!(
                "Supabase returned HTTP {}: {}",
                status,
                text.chars().take(300).collect::<String>()
            )));
        }
        if text.trim().is_empty() {
            return Ok(serde_json::Value::Array(vec![]));
        }
        serde_json::from_str(&text)
            .map_err(|e| ApiError::Upstream(format!("Supabase returned invalid JSON: {}", e)))
    }
}
