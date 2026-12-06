//! Nemotron 3.5 Lightning client, server-side only.
//! Endpoint: https://integrate.api.nvidia.com/v1/chat/completions,
//! OpenAI-compatible. The key comes from the NVIDIA_API_KEY environment
//! variable and never leaves the server: no route calls this from the
//! browser, and the key is never logged, never returned, never stored in
//! a row. Model is nvidia/nemotron-3.5-lightning-30b-a3b, Lightning only
//! in Phase 1. Ultra is a Phase 2 opt-in and is never the default.
//!
//! The client yields one text delta at a time from the provider's
//! server-sent event stream, so the handler can stream the reply to the
//! user as it arrives instead of buffering the whole answer.

use crate::errors::ApiError;
use futures_util::StreamExt;

pub const NEMOTRON_ENDPOINT: &str = "https://integrate.api.nvidia.com/v1/chat/completions";
pub const NEMOTRON_MODEL_LIGHTNING: &str = "nvidia/nemotron-3.5-lightning-30b-a3b";

#[derive(Debug, Clone, serde::Serialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Stream text deltas for a chat completion. Each item is one piece of
/// the assistant's reply, in order. The stream ends when the provider
/// sends [DONE]. An HTTP 429 from the provider is surfaced as
/// RateLimited; any other non-success status is Upstream.
pub async fn stream_completion(
    messages: &[ChatMessage],
) -> Result<impl futures_util::Stream<Item = Result<String, ApiError>>, ApiError> {
    let api_key = std::env::var("NVIDIA_API_KEY")
        .map_err(|_| ApiError::Internal("NVIDIA_API_KEY is not set".to_string()))?;
    let client = reqwest::Client::new();
    let resp = client
        .post(NEMOTRON_ENDPOINT)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .header("Accept", "text/event-stream")
        .json(&serde_json::json!({
            "model": NEMOTRON_MODEL_LIGHTNING,
            "messages": messages,
            "stream": true,
        }))
        .send()
        .await?;
    if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
        return Err(ApiError::RateLimited { retry_after_secs: 60 });
    }
    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(ApiError::Upstream(format!(
            "Nemotron returned HTTP {}: {}",
            status,
            text.chars().take(300).collect::<String>()
        )));
    }
    let byte_stream = resp.bytes_stream();
    let stream = byte_stream.flat_map(|chunk| {
        let deltas = match chunk {
            Err(e) => vec![Err(ApiError::Upstream(format!(
                "Nemotron stream failed: {}",
                e
            )))],
            Ok(bytes) => parse_sse_chunk(&bytes),
        };
        futures_util::stream::iter(deltas)
    });
    Ok(stream)
}

/// Parse one raw SSE byte chunk into zero or more text deltas.
/// Lines look like `data: {"choices":[{"delta":{"content":"..."}}]}`.
/// A line of `data: [DONE]` ends the provider stream and yields nothing.
fn parse_sse_chunk(bytes: &[u8]) -> Vec<Result<String, ApiError>> {
    let text = String::from_utf8_lossy(bytes);
    let mut deltas = Vec::new();
    for line in text.lines() {
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        match serde_json::from_str::<serde_json::Value>(data) {
            Ok(v) => {
                if let Some(content) = v
                    .get("choices")
                    .and_then(|c| c.get(0))
                    .and_then(|c| c.get("delta"))
                    .and_then(|d| d.get("content"))
                    .and_then(|c| c.as_str())
                {
                    if !content.is_empty() {
                        deltas.push(Ok(content.to_string()));
                    }
                }
            }
            Err(e) => deltas.push(Err(ApiError::Upstream(format!(
                "Nemotron sent an unreadable event: {}",
                e
            )))),
        }
    }
    deltas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_delta_lines() {
        let chunk = b"data: {\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"lo\"}}]}\n\ndata: [DONE]\n";
        let out = parse_sse_chunk(chunk);
        let texts: Vec<String> = out.into_iter().map(|r| r.unwrap()).collect();
        assert_eq!(texts, vec!["Hel".to_string(), "lo".to_string()]);
    }

    #[test]
    fn ignores_empty_and_done_lines() {
        let chunk = b": ping\ndata: [DONE]\n";
        assert!(parse_sse_chunk(chunk).is_empty());
    }
}
