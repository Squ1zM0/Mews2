//! Server-side-only Nemotron 3.5 Super VL client for Mews2.
//!
//! Talks to the NVIDIA NIM endpoint
//! `https://integrate.api.nvidia.com/v1/chat/completions`
//! (OpenAI-compatible) with model `nvidia/nemotron-3.5-super-vl-120b-a12b`.
//!
//! This is the vision slot of the locked model roster (decision d12):
//! image and video understanding. Unlike the text client, messages here
//! carry multipart content: text parts alongside `image_url` parts, so the
//! model can see images (public URL or base64 data URI). Video inputs are
//! passed the same way, as `image_url` parts pointing at a video URL,
//! which the model reads as frames.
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

/// Vision slot of the locked model roster (decision d12).
/// Do not silently switch models; the router picks this client only for
/// image and video understanding.
pub const MODEL_SUPER_VL: &str = "nvidia/nemotron-3.5-super-vl-120b-a12b";

/// Name of the environment variable that carries the NVIDIA API key.
pub const API_KEY_ENV: &str = "NVIDIA_API_KEY";

/// One part of a multipart message content block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentPart {
    /// A text part: `{"type": "text", "text": "..."}`.
    Text { text: String },
    /// An image part: `{"type": "image_url", "image_url": {"url": "..."}}`.
    /// The URL is a public HTTP(S) URL or a base64 data URI
    /// (`data:image/jpeg;base64,...`). Video URLs are passed the same way
    /// and the model reads them as frames.
    ImageUrl { image_url: ImageUrl },
}

impl ContentPart {
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text { text: text.into() }
    }

    pub fn image_url(url: impl Into<String>) -> Self {
        Self::ImageUrl { image_url: ImageUrl { url: url.into(), detail: None } }
    }

    /// Build an image part from raw base64 bytes plus a MIME type, e.g.
    /// `image/jpeg` or `image/png`. Produces a data URI.
    pub fn image_base64(mime: &str, base64: &str) -> Self {
        Self::image_url(format!("data:{mime};base64,{base64}"))
    }
}

/// The `image_url` object inside an image content part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageUrl {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ImageUrl {
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into(), detail: None }
    }

    /// OpenAI detail hint: `"auto"`, `"low"`, or `"high"`.
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// Message content: either a plain string (text-only message, serialized
/// exactly like the text client's messages) or a list of parts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Parts(Vec<ContentPart>),
}

impl From<String> for MessageContent {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for MessageContent {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

/// One chat message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: MessageContent,
}

impl Message {
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: "user".to_string(), content: MessageContent::Text(content.into()) }
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self { role: "system".to_string(), content: MessageContent::Text(content.into()) }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self { role: "assistant".to_string(), content: MessageContent::Text(content.into()) }
    }

    /// A user message with multipart content, e.g. text plus an image.
    pub fn user_with_parts(parts: Vec<ContentPart>) -> Self {
        Self { role: "user".to_string(), content: MessageContent::Parts(parts) }
    }

    /// Convenience: a user message asking about one image.
    pub fn user_with_image(text: impl Into<String>, image_url: impl Into<String>) -> Self {
        Self::user_with_parts(vec![
            ContentPart::text(text),
            ContentPart::image_url(image_url),
        ])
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
            model: MODEL_SUPER_VL.to_string(),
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

/// Server-side Super VL client. Holds the API key in memory only.
#[derive(Debug, Clone)]
pub struct VisionClient {
    key: String,
    http: reqwest::Client,
}

impl VisionClient {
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
        MODEL_SUPER_VL
    }

    /// Send a chat completion request and stream the reply back as
    /// [`StreamEvent`]s. The returned stream yields `Content` pieces in
    /// order and ends with a single `Finished` event.
    ///
    /// This method only *starts* the request; no LLM call is dispatched
    /// until the caller polls the stream. Callers must check the Mews2
    /// stop token before calling this method: a dispatch already sent
    /// cannot be recalled. Callers must also claim a slot from the shared
    /// 40 RPM limiter first: this client shares the budget with every
    /// other model client on the same key.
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
    fn model_and_endpoint_constants() {
        assert_eq!(MODEL_SUPER_VL, "nvidia/nemotron-3.5-super-vl-120b-a12b");
        assert_eq!(ENDPOINT, "https://integrate.api.nvidia.com/v1/chat/completions");
    }

    #[test]
    fn new_rejects_empty_key() {
        assert!(matches!(VisionClient::new(""), Err(ClientError::MissingApiKey)));
        assert!(matches!(VisionClient::new("   "), Err(ClientError::MissingApiKey)));
    }

    #[test]
    fn new_accepts_key_and_reports_model() {
        let client = VisionClient::new("test-key").unwrap();
        assert_eq!(client.model(), MODEL_SUPER_VL);
    }

    #[test]
    fn from_env_missing_key_errors() {
        std::env::remove_var(API_KEY_ENV);
        assert!(matches!(VisionClient::from_env(), Err(ClientError::MissingApiKey)));
    }

    #[test]
    fn text_message_serializes_as_plain_string() {
        let request = ChatRequest::new(vec![Message::user("hello")]);
        let json = serde_json::to_value(&request).unwrap();
        assert_eq!(json["model"], MODEL_SUPER_VL);
        assert_eq!(json["stream"], true);
        assert_eq!(json["messages"][0]["role"], "user");
        // Text-only content stays a plain string, like the text client.
        assert_eq!(json["messages"][0]["content"], "hello");
    }

    #[test]
    fn image_message_serializes_as_parts() {
        let request = ChatRequest::new(vec![Message::user_with_image(
            "What is in this image?",
            "https://example.com/photo.jpg",
        )])
        .with_temperature(0.2)
        .with_max_tokens(256);
        let json = serde_json::to_value(&request).unwrap();
        let content = &json["messages"][0]["content"];
        assert!(content.is_array(), "multipart content must serialize as an array");
        assert_eq!(content[0]["type"], "text");
        assert_eq!(content[0]["text"], "What is in this image?");
        assert_eq!(content[1]["type"], "image_url");
        assert_eq!(content[1]["image_url"]["url"], "https://example.com/photo.jpg");
        // f32 0.2 serializes approximately; compare with tolerance.
        assert!((json["temperature"].as_f64().unwrap() - 0.2).abs() < 1e-6);
        assert_eq!(json["max_tokens"], 256);
    }

    #[test]
    fn base64_image_part_builds_data_uri() {
        let part = ContentPart::image_base64("image/png", "iVBORw0KGgoAAAANSUhEUg==");
        let json = serde_json::to_value(&part).unwrap();
        assert_eq!(json["type"], "image_url");
        assert_eq!(
            json["image_url"]["url"],
            "data:image/png;base64,iVBORw0KGgoAAAANSUhEUg=="
        );
    }

    #[test]
    fn image_url_detail_serializes_when_set() {
        let mut image = ImageUrl::new("https://example.com/photo.jpg");
        image = image.with_detail("high");
        let json = serde_json::to_value(&ContentPart::ImageUrl { image_url: image }).unwrap();
        assert_eq!(json["image_url"]["detail"], "high");
        // Detail is omitted when unset.
        let plain = serde_json::to_value(ContentPart::image_url("https://example.com/x.jpg"))
            .unwrap();
        assert!(plain["image_url"].get("detail").is_none());
    }

    #[test]
    fn multipart_and_text_parts_mix_in_order() {
        let message = Message::user_with_parts(vec![
            ContentPart::text("First"),
            ContentPart::image_url("https://example.com/a.jpg"),
            ContentPart::text("Second"),
            ContentPart::image_url("https://example.com/b.jpg"),
        ]);
        let json = serde_json::to_value(&message).unwrap();
        let content = json["content"].as_array().unwrap();
        assert_eq!(content.len(), 4);
        assert_eq!(content[0]["text"], "First");
        assert_eq!(content[1]["image_url"]["url"], "https://example.com/a.jpg");
        assert_eq!(content[2]["text"], "Second");
        assert_eq!(content[3]["image_url"]["url"], "https://example.com/b.jpg");
    }

    #[test]
    fn parse_sse_data_content() {
        let events = parse_sse_data(
            r#"{"choices":[{"delta":{"content":"A cat"},"finish_reason":null}]}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!(events, vec![StreamEvent::Content("A cat".to_string())]);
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
}
