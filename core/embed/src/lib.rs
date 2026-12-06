//! Server-side-only Nemotron 3.5 Embed 8B client for Mews2.
//!
//! Talks to the NVIDIA NIM embeddings endpoint
//! `https://integrate.api.nvidia.com/v1/embeddings`
//! (OpenAI-compatible) with model `nvidia/nemotron-3.5-embed-8b`.
//!
//! This is the embedding slot of the locked model roster (decision d12,
//! Dec 5, 2026): search and memory, turning text into searchable vectors.
//! One specialist model per capability; the router picks this client for
//! memory-search work only, never for chat, code, or video.
//!
//! SECURITY: this crate is server-side only. The API key lives in the
//! `NVIDIA_API_KEY` environment variable (Vercel env var in production) and
//! is never shipped to a browser, never logged, and never written to disk.
//! Do not compile this crate for a wasm/browser target.
//!
//! The key is not supplied in this build environment and no live call is
//! made here; verification is unit tests only (request serialization,
//! response parsing, missing-key rejection, batch handling).

use serde::{Deserialize, Serialize};

/// The NVIDIA NIM embeddings endpoint.
pub const ENDPOINT: &str = "https://integrate.api.nvidia.com/v1/embeddings";

/// Embedding model. Locked roster slot, decided Dec 5, 2026.
/// Do not silently switch models; the router picks this one for embeddings.
pub const MODEL_EMBED: &str = "nvidia/nemotron-3.5-embed-8b";

/// Name of the environment variable that carries the NVIDIA API key.
pub const API_KEY_ENV: &str = "NVIDIA_API_KEY";

/// Request for embeddings. `input` is always sent as an array so single
/// and batch calls share one shape; the endpoint accepts both.
#[derive(Debug, Clone, Serialize)]
pub struct EmbedRequest {
    pub model: String,
    pub input: Vec<String>,
    /// Optional input type, e.g. "query" for a search query or "passage"
    /// for text being indexed. Omitted when not set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_type: Option<String>,
}

impl EmbedRequest {
    pub fn new(texts: Vec<String>) -> Self {
        Self { model: MODEL_EMBED.to_string(), input: texts, input_type: None }
    }

    pub fn with_input_type(mut self, input_type: impl Into<String>) -> Self {
        self.input_type = Some(input_type.into());
        self
    }
}

/// Shape of one embedding in an OpenAI-compatible embeddings response.
#[derive(Debug, Clone, Deserialize)]
pub struct EmbeddingData {
    #[allow(dead_code)]
    pub object: Option<String>,
    pub embedding: Vec<f32>,
    pub index: usize,
}

/// Shape of the OpenAI-compatible embeddings response body.
#[derive(Debug, Clone, Deserialize)]
pub struct EmbedResponse {
    pub data: Vec<EmbeddingData>,
    #[allow(dead_code)]
    pub model: Option<String>,
    #[allow(dead_code)]
    pub usage: Option<serde_json::Value>,
}

/// Parse an embeddings response body into vectors, ordered by input index.
///
/// Returns the vectors in the order of the `index` field, so callers can
/// rely on position matching the request order even if the endpoint ever
/// returns rows out of order.
pub fn parse_embeddings(body: &str) -> Result<Vec<Vec<f32>>, EmbedError> {
    let response: EmbedResponse = serde_json::from_str(body)?;
    let mut data = response.data;
    data.sort_by_key(|d| d.index);
    Ok(data.into_iter().map(|d| d.embedding).collect())
}

/// Errors from the client.
#[derive(Debug, thiserror::Error)]
pub enum EmbedError {
    #[error("NVIDIA_API_KEY is not set or is empty")]
    MissingApiKey,
    #[error("no texts to embed: input list is empty or contains an empty text")]
    EmptyInput,
    #[error("HTTP error from NVIDIA endpoint: {0}")]
    HttpStatus(reqwest::StatusCode),
    #[error("transport error: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("invalid JSON in response: {0}")]
    Json(#[from] serde_json::Error),
}

/// Server-side Nemotron embeddings client. Holds the API key in memory only.
#[derive(Debug, Clone)]
pub struct EmbedClient {
    key: String,
    http: reqwest::Client,
}

impl EmbedClient {
    /// Build a client from an explicit key. Prefer `from_env` in production
    /// so the key is never passed through application code.
    pub fn new(key: impl Into<String>) -> Result<Self, EmbedError> {
        let key = key.into();
        if key.trim().is_empty() {
            return Err(EmbedError::MissingApiKey);
        }
        Ok(Self { key, http: reqwest::Client::new() })
    }

    /// Build a client from the `NVIDIA_API_KEY` environment variable.
    pub fn from_env() -> Result<Self, EmbedError> {
        match std::env::var(API_KEY_ENV) {
            Ok(key) => Self::new(key),
            Err(_) => Err(EmbedError::MissingApiKey),
        }
    }

    /// The model this client uses.
    pub fn model(&self) -> &'static str {
        MODEL_EMBED
    }

    /// Embed a batch of texts. Returns one float vector per input text, in
    /// request order. One HTTP request per call; the caller is responsible
    /// for claiming a slot from the shared 40 RPM limiter and checking the
    /// Mews2 stop token before dispatch: a dispatch already sent cannot
    /// be recalled.
    pub async fn embed(&self, texts: Vec<String>) -> Result<Vec<Vec<f32>>, EmbedError> {
        if texts.is_empty() || texts.iter().any(|t| t.trim().is_empty()) {
            return Err(EmbedError::EmptyInput);
        }
        let request = EmbedRequest::new(texts);
        self.embed_request(request).await
    }

    /// Embed a single text. Convenience wrapper over [`Self::embed`].
    pub async fn embed_one(&self, text: impl Into<String>) -> Result<Vec<f32>, EmbedError> {
        let mut vectors = self.embed(vec![text.into()]).await?;
        Ok(vectors.pop().unwrap_or_default())
    }

    /// Embed with a fully built request (e.g. with `input_type` set).
    pub async fn embed_request(&self, request: EmbedRequest) -> Result<Vec<Vec<f32>>, EmbedError> {
        if request.input.is_empty() || request.input.iter().any(|t| t.trim().is_empty()) {
            return Err(EmbedError::EmptyInput);
        }
        let response = self
            .http
            .post(ENDPOINT)
            .bearer_auth(&self.key)
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(EmbedError::HttpStatus(response.status()));
        }

        let body = response.text().await?;
        parse_embeddings(&body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_and_endpoint_constants() {
        assert_eq!(MODEL_EMBED, "nvidia/nemotron-3.5-embed-8b");
        assert_eq!(ENDPOINT, "https://integrate.api.nvidia.com/v1/embeddings");
    }

    #[test]
    fn new_rejects_empty_key() {
        assert!(matches!(EmbedClient::new(""), Err(EmbedError::MissingApiKey)));
        assert!(matches!(EmbedClient::new("   "), Err(EmbedError::MissingApiKey)));
    }

    #[test]
    fn new_accepts_key_and_reports_model() {
        let client = EmbedClient::new("test-key").unwrap();
        assert_eq!(client.model(), MODEL_EMBED);
    }

    #[test]
    fn from_env_missing_key_errors() {
        std::env::remove_var(API_KEY_ENV);
        assert!(matches!(EmbedClient::from_env(), Err(EmbedError::MissingApiKey)));
    }

    #[test]
    fn request_serializes_single_as_array() {
        let request = EmbedRequest::new(vec!["hello".to_string()]);
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["model"], MODEL_EMBED);
        assert_eq!(json["input"], serde_json::json!(["hello"]));
        assert!(json.get("input_type").is_none());
    }

    #[test]
    fn request_serializes_batch_and_input_type() {
        let request = EmbedRequest::new(vec!["a".to_string(), "b".to_string(), "c".to_string()])
            .with_input_type("query");
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["input"], serde_json::json!(["a", "b", "c"]));
        assert_eq!(json["input_type"], "query");
    }

    #[test]
    fn parse_response_single() {
        let body = r#"{"object":"list","data":[{"object":"embedding","embedding":[0.1,0.2,0.3],"index":0}],"model":"nvidia/nemotron-3.5-embed-8b","usage":{"prompt_tokens":2,"total_tokens":2}}"#;
        let vectors = parse_embeddings(body).unwrap();
        assert_eq!(vectors.len(), 1);
        assert!((vectors[0][0] - 0.1).abs() < 1e-6);
        assert!((vectors[0][2] - 0.3).abs() < 1e-6);
    }

    #[test]
    fn parse_response_batch_sorted_by_index() {
        let body = r#"{"object":"list","data":[
            {"object":"embedding","embedding":[0.9],"index":2},
            {"object":"embedding","embedding":[0.1],"index":0},
            {"object":"embedding","embedding":[0.5],"index":1}
        ],"model":"nvidia/nemotron-3.5-embed-8b"}"#;
        let vectors = parse_embeddings(body).unwrap();
        assert_eq!(vectors.len(), 3);
        assert!((vectors[0][0] - 0.1).abs() < 1e-6);
        assert!((vectors[1][0] - 0.5).abs() < 1e-6);
        assert!((vectors[2][0] - 0.9).abs() < 1e-6);
    }

    #[test]
    fn parse_response_empty_data() {
        let body = r#"{"object":"list","data":[],"model":"nvidia/nemotron-3.5-embed-8b"}"#;
        let vectors = parse_embeddings(body).unwrap();
        assert!(vectors.is_empty());
    }

    #[test]
    fn parse_response_bad_json_errors() {
        assert!(matches!(parse_embeddings("{not json"), Err(EmbedError::Json(_))));
    }

    #[test]
    fn parse_response_missing_embedding_errors() {
        let body = r#"{"object":"list","data":[{"object":"embedding","index":0}]}"#;
        assert!(matches!(parse_embeddings(body), Err(EmbedError::Json(_))));
    }

    #[tokio::test]
    async fn embed_empty_input_errors_without_dispatch() {
        let client = EmbedClient::new("test-key").unwrap();
        assert!(matches!(client.embed(vec![]).await, Err(EmbedError::EmptyInput)));
        assert!(matches!(
            client.embed_request(EmbedRequest::new(vec![])).await,
            Err(EmbedError::EmptyInput)
        ));
        // Empty strings are rejected client-side, so no dispatch is attempted.
        assert!(matches!(client.embed_one("").await, Err(EmbedError::EmptyInput)));
        assert!(matches!(
            client.embed(vec!["ok".to_string(), "  ".to_string()]).await,
            Err(EmbedError::EmptyInput)
        ));
    }
}
