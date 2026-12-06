//! Server-side-only Poolside Laguna XS 2.1 coding client for Mews2.
//!
//! Talks to the NVIDIA NIM endpoint
//! `https://integrate.api.nvidia.com/v1/chat/completions`
//! (OpenAI-compatible) with model `poolside/laguna-xs-2.1`.
//!
//! This is the coding specialist in the locked model roster (decision d12,
//! Dec 5, 2026): the agent routes code work to this client, chat and
//! reasoning to the Nemotron Lightning client (`mews2_client`). Same free
//! NVIDIA key, same endpoint, same shared 40 RPM budget.
//!
//! SECURITY: this crate is server-side only. The API key lives in the
//! `NVIDIA_API_KEY` environment variable (Vercel env var in production) and
//! is never shipped to a browser, never logged, and never written to disk.
//! Do not compile this crate for a wasm/browser target.

use futures_util::Stream;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::pin::Pin;

/// The NVIDIA NIM chat completions endpoint.
pub const ENDPOINT: &str = "https://integrate.api.nvidia.com/v1/chat/completions";

/// Coding specialist, locked roster Dec 5, 2026. Purpose-built coding
/// model, free endpoint on the same NVIDIA key, 262K context.
/// Do not silently switch models; the router picks this one for code only.
pub const MODEL_LAGUNA: &str = "poolside/laguna-xs-2.1";

/// Name of the environment variable that carries the NVIDIA API key.
pub const API_KEY_ENV: &str = "NVIDIA_API_KEY";

/// One chat message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: "user".to_string(), content: content.into() }
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self { role: "system".to_string(), content: content.into() }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self { role: "assistant".to_string(), content: content.into() }
    }
}

/// Request for a streaming chat completion.
#[derive(Debug, Clone, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    /// Always true for this client; the endpoint streams SSE.
    pub stream: bool,
}

impl ChatRequest {
    pub fn new(messages: Vec<Message>) -> Self {
        Self {
            model: MODEL_LAGUNA.to_string(),
            messages,
            temperature: None,
            max_tokens: None,
            stream: true,
        }
    }

    pub fn with_temperature(mut self, temperature: f32) -> Self {
        self.temperature = Some(temperature);
        self
    }

    pub fn with_max_tokens(mut self, max_tokens: u32) -> Self {
        self.max_tokens = Some(max_tokens);
        self
    }
}

/// One event from a streaming completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamEvent {
    /// A piece of generated text.
    Content(String),
    /// The model signalled it is done; the string is the finish reason, if any.
    Finished(Option<String>),
}

/// Errors from the client.
#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("NVIDIA_API_KEY is not set or is empty")]
    MissingApiKey,
    #[error("HTTP error from NVIDIA endpoint: {0}")]
    HttpStatus(reqwest::StatusCode),
    #[error("transport error: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("invalid JSON in stream: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid SSE data: {0}")]
    Sse(String),
}

type BoxStream<T> = Pin<Box<dyn Stream<Item = T> + Send>>;

/// Server-side Laguna coding client. Holds the API key in memory only.
#[derive(Debug, Clone)]
pub struct LagunaClient {
    key: String,
    http: reqwest::Client,
}

impl LagunaClient {
    /// Build a client from an explicit key. Prefer `from_env` in production
    /// so the key is never passed through application code.
    pub fn new(key: impl Into<String>) -> Result<Self, ClientError> {
        let key = key.into();
        if key.trim().is_empty() {
            return Err(ClientError::MissingApiKey);
        }
        Ok(Self { key, http: reqwest::Client::new() })
    }

    /// Build a client from the `NVIDIA_API_KEY` environment variable.
    pub fn from_env() -> Result<Self, ClientError> {
        match std::env::var(API_KEY_ENV) {
            Ok(key) => Self::new(key),
            Err(_) => Err(ClientError::MissingApiKey),
        }
    }

    /// The model this client uses.
    pub fn model(&self) -> &'static str {
        MODEL_LAGUNA
    }

    /// Send a chat completion request and stream the reply back as
    /// [`StreamEvent`]s. The returned stream yields `Content` pieces in
    /// order and ends with a single `Finished` event.
    ///
    /// This method only *starts* the request; no LLM call is dispatched
    /// until the caller polls the stream. Callers must check the Mews2
    /// stop token before calling this method: a dispatch already sent
    /// cannot be recalled. Callers must also claim a slot from the shared
    /// 40 RPM limiter first: Laguna shares the same budget as Lightning.
    pub async fn chat_completion_stream(
        &self,
        request: ChatRequest,
    ) -> Result<BoxStream<Result<StreamEvent, ClientError>>, ClientError> {
        let response = self
            .http
            .post(ENDPOINT)
            .bearer_auth(&self.key)
            .header("Content-Type", "application/json")
            .header("Accept", "text/event-stream")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(ClientError::HttpStatus(response.status()));
        }

        let byte_stream = response.bytes_stream();
        let stream = async_stream(byte_stream);
        Ok(Box::pin(stream))
    }
}

/// Shape of one streamed chunk from the OpenAI-compatible endpoint.
#[derive(Debug, Deserialize)]
struct StreamChunk {
    choices: Vec<StreamChoice>,
}

#[derive(Debug, Deserialize)]
struct StreamChoice {
    delta: StreamDelta,
    #[serde(default)]
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StreamDelta {
    #[serde(default)]
    content: Option<String>,
}

/// Parse one SSE `data:` line body into stream events.
///
/// Returns `Ok(None)` for the `[DONE]` terminator, `Ok(Some(events))` for a
/// chunk (content, finish reason, or both), and `Err` for malformed JSON.
pub fn parse_sse_data(data: &str) -> Result<Option<Vec<StreamEvent>>, ClientError> {
    let data = data.trim();
    if data.is_empty() || data == "[DONE]" {
        return Ok(None);
    }
    let chunk: StreamChunk = serde_json::from_str(data)?;
    let mut events = Vec::new();
    for choice in chunk.choices {
        if let Some(content) = choice.delta.content {
            if !content.is_empty() {
                events.push(StreamEvent::Content(content));
            }
        }
        if let Some(reason) = choice.finish_reason {
            events.push(StreamEvent::Finished(Some(reason)));
        }
    }
    Ok(Some(events))
}

/// Turn a byte stream of SSE text into a stream of [`StreamEvent`]s.
///
/// Accumulates bytes, splits on newlines, parses `data:` lines, and ignores
/// anything else (event names, comments, blank lines). Events from one chunk
/// are queued and yielded one at a time, in order. The stream ends with a
/// single `Finished` event, whether the endpoint sent `[DONE]` or simply
/// closed the connection.
fn async_stream<S>(byte_stream: S) -> impl Stream<Item = Result<StreamEvent, ClientError>> + Send
where
    S: Stream<Item = Result<bytes::Bytes, reqwest::Error>> + Send + Unpin + 'static,
{
    use std::collections::VecDeque;

    struct State<S> {
        lines: S,
        buf: String,
        pending: VecDeque<StreamEvent>,
        done: bool,
    }

    let lines = byte_stream.map(|item| item.map_err(ClientError::Transport));
    let state = State { lines, buf: String::new(), pending: VecDeque::new(), done: false };

    futures_util::stream::unfold(state, |mut state| async move {
        if state.done {
            return None;
        }
        // Yield any queued events first.
        if let Some(event) = state.pending.pop_front() {
            return Some((Ok(event), state));
        }
        loop {
            // Drain a complete line already in the buffer.
            if let Some(pos) = state.buf.find('\n') {
                let line = state.buf[..pos].trim_end_matches('\r').to_string();
                state.buf.drain(..=pos);
                if let Some(rest) = line.strip_prefix("data:") {
                    match parse_sse_data(rest.trim()) {
                        Ok(None) => {
                            // [DONE] terminator.
                            state.done = true;
                            return Some((Ok(StreamEvent::Finished(None)), state));
                        }
                        Ok(Some(events)) => {
                            if events.is_empty() {
                                continue;
                            }
                            state.pending.extend(events);
                            let first = state.pending.pop_front().unwrap();
                            return Some((Ok(first), state));
                        }
                        Err(e) => return Some((Err(e), state)),
                    }
                }
                // Not a data line; ignore and keep draining.
                continue;
            }
            // Need more bytes.
            match state.lines.next().await {
                Some(Ok(bytes)) => {
                    state.buf.push_str(&String::from_utf8_lossy(&bytes));
                }
                Some(Err(e)) => return Some((Err(e), state)),
                None => {
                    // Stream ended without [DONE]; treat as finished.
                    state.done = true;
                    return Some((Ok(StreamEvent::Finished(None)), state));
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_constant_is_laguna() {
        assert_eq!(MODEL_LAGUNA, "poolside/laguna-xs-2.1");
        assert_eq!(ENDPOINT, "https://integrate.api.nvidia.com/v1/chat/completions");
    }

    #[test]
    fn new_rejects_empty_key() {
        assert!(matches!(LagunaClient::new(""), Err(ClientError::MissingApiKey)));
        assert!(matches!(LagunaClient::new("   "), Err(ClientError::MissingApiKey)));
    }

    #[test]
    fn new_accepts_key_and_reports_model() {
        let client = LagunaClient::new("test-key").unwrap();
        assert_eq!(client.model(), MODEL_LAGUNA);
    }

    #[test]
    fn from_env_missing_key_errors() {
        std::env::remove_var(API_KEY_ENV);
        assert!(matches!(LagunaClient::from_env(), Err(ClientError::MissingApiKey)));
    }

    #[test]
    fn request_serializes_with_stream_true() {
        let request = ChatRequest::new(vec![Message::user("hello")])
            .with_temperature(0.7)
            .with_max_tokens(512);
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["model"], MODEL_LAGUNA);
        assert_eq!(json["stream"], true);
        assert_eq!(json["messages"][0]["role"], "user");
        assert_eq!(json["messages"][0]["content"], "hello");
        // f32 0.7 serializes as 0.699999988079071; compare approximately.
        assert!((json["temperature"].as_f64().unwrap() - 0.7).abs() < 1e-6);
        assert_eq!(json["max_tokens"], 512);
    }

    #[test]
    fn request_defaults_omit_optional_fields() {
        let request = ChatRequest::new(vec![Message::system("You are a coding assistant.")]);
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["model"], MODEL_LAGUNA);
        assert!(json.get("temperature").is_none());
        assert!(json.get("max_tokens").is_none());
    }

    #[test]
    fn parse_sse_data_content() {
        let events = parse_sse_data(
            r#"{"choices":[{"delta":{"content":"Hello"},"finish_reason":null}]}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(events, vec![StreamEvent::Content("Hello".to_string())]);
    }

    #[test]
    fn parse_sse_data_done() {
        assert_eq!(parse_sse_data("[DONE]").unwrap(), None);
        assert_eq!(parse_sse_data("").unwrap(), None);
    }

    #[test]
    fn parse_sse_data_finish_reason() {
        let events = parse_sse_data(
            r#"{"choices":[{"delta":{},"finish_reason":"stop"}]}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(events, vec![StreamEvent::Finished(Some("stop".to_string()))]);
    }

    #[test]
    fn parse_sse_data_bad_json_errors() {
        assert!(matches!(parse_sse_data("{not json"), Err(ClientError::Json(_))));
    }

    #[test]
    fn parse_sse_data_content_and_finish_together() {
        let events = parse_sse_data(
            r#"{"choices":[{"delta":{"content":"fn main() {}"},"finish_reason":"stop"}]}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            events,
            vec![
                StreamEvent::Content("fn main() {}".to_string()),
                StreamEvent::Finished(Some("stop".to_string())),
            ]
        );
    }
}
