//! Error type and JSON error responses for the chat API.
//! Every error response is JSON: {"error": {"code": ..., "message": ...}}.
//! Status codes: 400 bad input, 401 no/invalid session, 403 not yours,
//! 404 not found, 409 conflict (duplicate fingerprint, main chat refused),
//! 429 rate limit hit, 499 client closed / run cancelled by stop token,
//! 502 upstream (Supabase or NVIDIA) failed.
//!
//! Response types follow vercel_runtime 2.4.1 (verified against the
//! vendored crate source): Response is hyper::Response, the body type is
//! ResponseBody, built with ResponseBody::from(String).

use http::StatusCode;
use serde_json::json;
use vercel_runtime::{Response, ResponseBody};

#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    Unauthorized(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    RateLimited { retry_after_secs: u64 },
    Cancelled(String),
    Upstream(String),
    Internal(String),
}

impl ApiError {
    pub fn status(&self) -> StatusCode {
        match self {
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden(_) => StatusCode::FORBIDDEN,
            ApiError::NotFound(_) => StatusCode::NOT_FOUND,
            ApiError::Conflict(_) => StatusCode::CONFLICT,
            ApiError::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
            ApiError::Cancelled(_) => StatusCode::from_u16(499).unwrap_or(StatusCode::BAD_REQUEST),
            ApiError::Upstream(_) => StatusCode::BAD_GATEWAY,
            ApiError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            ApiError::BadRequest(_) => "bad_request",
            ApiError::Unauthorized(_) => "unauthorized",
            ApiError::Forbidden(_) => "forbidden",
            ApiError::NotFound(_) => "not_found",
            ApiError::Conflict(_) => "conflict",
            ApiError::RateLimited { .. } => "rate_limited",
            ApiError::Cancelled(_) => "cancelled",
            ApiError::Upstream(_) => "upstream_error",
            ApiError::Internal(_) => "internal_error",
        }
    }

    pub fn message(&self) -> String {
        match self {
            ApiError::BadRequest(m)
            | ApiError::Unauthorized(m)
            | ApiError::Forbidden(m)
            | ApiError::NotFound(m)
            | ApiError::Conflict(m)
            | ApiError::Cancelled(m)
            | ApiError::Upstream(m)
            | ApiError::Internal(m) => m.clone(),
            ApiError::RateLimited { retry_after_secs } => format!(
                "40 requests per minute limit reached. Retry after {} seconds.",
                retry_after_secs
            ),
        }
    }

    pub fn into_response(self) -> Response<ResponseBody> {
        let status = self.status();
        let mut builder = Response::builder()
            .status(status)
            .header("content-type", "application/json");
        if let ApiError::RateLimited { retry_after_secs } = &self {
            builder = builder.header("retry-after", retry_after_secs.to_string());
        }
        builder
            .body(ResponseBody::from(
                json!({"error": {"code": self.code(), "message": self.message()}}).to_string(),
            ))
            .unwrap_or_else(|_| {
                Response::builder()
                    .status(StatusCode::INTERNAL_SERVER_ERROR)
                    .body(ResponseBody::from(
                        "{\"error\":{\"code\":\"internal_error\"}}".to_string(),
                    ))
                    .expect("fallback response builds")
            })
    }
}

impl From<reqwest::Error> for ApiError {
    fn from(e: reqwest::Error) -> Self {
        ApiError::Upstream(format!("upstream request failed: {}", e))
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(e: serde_json::Error) -> Self {
        ApiError::BadRequest(format!("invalid JSON: {}", e))
    }
}

/// Build a 200 JSON response from any serializable value.
pub fn json_ok<T: serde::Serialize>(value: &T) -> Response<ResponseBody> {
    Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "application/json")
        .body(ResponseBody::from(
            serde_json::to_string(value).unwrap_or_else(|_| "{}".to_string()),
        ))
        .expect("json response builds")
}
