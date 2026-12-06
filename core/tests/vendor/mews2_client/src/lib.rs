//! Nemotron 3.5 Lightning client for Mews2.
//!
//! Implements MASTER.xml `llm`:
//! - Provider: NVIDIA NIM, free tier. Endpoint
//!   `https://integrate.api.nvidia.com/v1/chat/completions`, OpenAI-compatible.
//! - Phase 1 model, and the only default: `nvidia/nemotron-3.5-lightning-30b-a3b`.
//!   Ultra is a Phase 2 opt-in and is never silently switched to.
//! - The key lives only in secure storage / Vercel env vars. It is never copied
//!   into chat, files, or docs. The client reads it from the caller, never
//!   from a hardcoded value.
//! - Server-side only: this client runs in a Rust Vercel Function, never in
//!   the browser.
//! - Rate limit: 40 requests per minute, counting requests not tokens, enforced
//!   by `mews2_limiter`, not by this crate.
//!
//! HTTP goes through the [`Transport`] trait so tests can inject a mock and
//! prove no real request is ever made. `NemotronClient::new(key)` uses the
//! real ureq transport; `NemotronClient::with_transport(key, transport)` is
//! the test seam.
//!
//! This is a reference implementation of the specified public interface. The
//! production crate (sibling agent C1) replaces this file with the same
//! interface, adding streaming.

use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// Phase 1 model. The only default. Do not silently switch variants.
pub const DEFAULT_MODEL: &str = "nvidia/nemotron-3.5-lightning-30b-a3b";
/// NVIDIA NIM chat completions endpoint, OpenAI-compatible.
pub const ENDPOINT: &str = "https://integrate.api.nvidia.com/v1/chat/completions";

/// One chat message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn user(content: impl Into<String>) -> Self {
        ChatMessage {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    pub fn system(content: impl Into<String>) -> Self {
        ChatMessage {
            role: "system".to_string(),
            content: content.into(),
        }
    }
}

/// Failures from [`NemotronClient::chat`].
#[derive(Debug)]
pub enum ClientError {
    /// The HTTP transport itself failed (network, TLS, timeout).
    Transport(String),
    /// The provider answered with a non-2xx status.
    Api { status: u16, body: String },
    /// The response was not usable OpenAI-compatible JSON.
    Parse(String),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ClientError::Transport(msg) => write!(f, "transport error: {msg}"),
            ClientError::Api { status, body } => {
                write!(f, "provider error {status}: {body}")
            }
            ClientError::Parse(msg) => write!(f, "unparsable response: {msg}"),
        }
    }
}

impl std::error::Error for ClientError {}

/// Pluggable HTTP transport. The production transport posts JSON with a
/// Bearer key; tests substitute a mock that records calls and returns canned
/// OpenAI-compatible JSON. The mock is how integration tests prove a
/// cancelled dispatch never touches the network.
pub trait Transport: Send + Sync {
    /// POST `body` as JSON to `url` with `Authorization: Bearer <key>`.
    /// Returns the response body on 2xx, or `Err` otherwise.
    fn post_json(&self, url: &str, bearer_key: &str, body: &str) -> Result<String, ClientError>;
}

/// Real HTTP transport backed by ureq. Only built with the
/// `real-transport` feature (the default). Test builds use
/// `--no-default-features` and never touch this code; the integration tests
/// only ever use mock transports.
#[cfg(feature = "real-transport")]
pub struct UreqTransport;

#[cfg(feature = "real-transport")]
impl Transport for UreqTransport {
    fn post_json(&self, url: &str, bearer_key: &str, body: &str) -> Result<String, ClientError> {
        let response = ureq::post(url)
            .set("Authorization", &format!("Bearer {bearer_key}"))
            .set("Content-Type", "application/json")
            .send_string(body);
        match response {
            Ok(resp) => resp
                .into_string()
                .map_err(|e| ClientError::Transport(e.to_string())),
            Err(ureq::Error::Status(status, resp)) => Err(ClientError::Api {
                status,
                body: resp.into_string().unwrap_or_default(),
            }),
            Err(e) => Err(ClientError::Transport(e.to_string())),
        }
    }
}

/// Fallback transport used when the `real-transport` feature is off. It
/// keeps the `NemotronClient::new(key)` interface identical in every build;
/// any dispatch attempted through it fails loudly instead of silently
/// pretending to send. Production builds always enable `real-transport`.
#[cfg(not(feature = "real-transport"))]
pub struct UnavailableTransport;

#[cfg(not(feature = "real-transport"))]
impl Transport for UnavailableTransport {
    fn post_json(&self, _url: &str, _bearer_key: &str, _body: &str) -> Result<String, ClientError> {
        Err(ClientError::Transport(
            "real transport not enabled in this build (rebuild with the real-transport feature)"
                .to_string(),
        ))
    }
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    content: Option<String>,
}

/// Server-side Nemotron 3.5 Lightning client.
pub struct NemotronClient {
    key: String,
    model: String,
    endpoint: String,
    transport: Arc<dyn Transport>,
}

impl NemotronClient {
    /// Build a client with the real HTTP transport. `key` is the Mews2
    /// NVIDIA API key, supplied by the caller from secure storage / env vars.
    /// With the `real-transport` feature (the default) this is the ureq
    /// transport; without it, the client is built with the unavailable
    /// transport and any dispatch fails loudly. Tests use `with_transport`
    /// with a mock and never call this.
    pub fn new(key: impl Into<String>) -> Self {
        #[cfg(feature = "real-transport")]
        let transport: Arc<dyn Transport> = Arc::new(UreqTransport);
        #[cfg(not(feature = "real-transport"))]
        let transport: Arc<dyn Transport> = Arc::new(UnavailableTransport);
        Self::with_transport(key, transport)
    }

    /// Build a client with an explicit transport. The test seam: pass a mock
    /// transport to prove what is and is not dispatched.
    pub fn with_transport(key: impl Into<String>, transport: Arc<dyn Transport>) -> Self {
        NemotronClient {
            key: key.into(),
            model: DEFAULT_MODEL.to_string(),
            endpoint: ENDPOINT.to_string(),
            transport,
        }
    }

    /// The model this client will call. Always the Phase 1 default unless
    /// the caller explicitly overrides it through [`NemotronClient::with_model`].
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Override the model explicitly (Phase 2 Ultra opt-in only). Never used
    /// implicitly; the default stays Lightning.
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }

    /// Send one chat turn and return the assistant's text content.
    pub fn chat(&self, messages: &[ChatMessage]) -> Result<String, ClientError> {
        let request = ChatRequest {
            model: self.model.clone(),
            messages: messages.to_vec(),
        };
        let body = serde_json::to_string(&request)
            .map_err(|e| ClientError::Parse(e.to_string()))?;
        let raw = self
            .transport
            .post_json(&self.endpoint, &self.key, &body)?;
        let parsed: ChatResponse = serde_json::from_str(&raw)
            .map_err(|e| ClientError::Parse(e.to_string()))?;
        let choice = parsed
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| ClientError::Parse("response has no choices".to_string()))?;
        choice
            .message
            .content
            .ok_or_else(|| ClientError::Parse("choice has no content".to_string()))
    }

    /// Convenience: one user message, one assistant reply.
    pub fn chat_text(&self, prompt: &str) -> Result<String, ClientError> {
        self.chat(&[ChatMessage::user(prompt)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct MockTransport {
        calls: Mutex<Vec<String>>,
        reply: String,
    }

    impl Transport for MockTransport {
        fn post_json(&self, url: &str, _key: &str, body: &str) -> Result<String, ClientError> {
            assert_eq!(url, ENDPOINT);
            self.calls.lock().unwrap().push(body.to_string());
            Ok(self.reply.clone())
        }
    }

    fn canned(content: &str) -> String {
        serde_json::json!({
            "id": "chatcmpl-mock",
            "choices": [{ "index": 0, "message": { "role": "assistant", "content": content }, "finish_reason": "stop" }],
            "usage": { "prompt_tokens": 4, "completion_tokens": 2, "total_tokens": 6 }
        })
        .to_string()
    }

    #[test]
    fn chat_returns_assistant_content() {
        let transport = Arc::new(MockTransport {
            calls: Mutex::new(Vec::new()),
            reply: canned("hello from nemotron"),
        });
        let client = NemotronClient::with_transport("test-key", transport.clone());
        assert_eq!(client.model(), DEFAULT_MODEL);
        let reply = client.chat_text("hi").unwrap();
        assert_eq!(reply, "hello from nemotron");
        assert_eq!(transport.calls.lock().unwrap().len(), 1);
    }

    #[test]
    fn chat_rejects_response_without_choices() {
        let transport = Arc::new(MockTransport {
            calls: Mutex::new(Vec::new()),
            reply: r#"{"choices": []}"#.to_string(),
        });
        let client = NemotronClient::with_transport("test-key", transport);
        assert!(client.chat_text("hi").is_err());
    }
}
