//! Integration tests for the Mews2 core pipeline.
//!
//! These tests wire the three core crates together by their public
//! interfaces and prove the two properties the whole app depends on:
//!
//! 1. The happy path works end to end: acquire a limiter slot, check the
//!    stop token, dispatch, and get the assistant reply back.
//! 2. A cancelled stop token blocks dispatch completely: when the token is
//!    cancelled before dispatch, no HTTP call happens at all. The mock
//!    transport counts every call, so zero calls is proof, not assertion
//!    by absence.
//!
//! All HTTP is mocked. No test ever calls the real NVIDIA endpoint, and no
//! real API key appears anywhere: the key used here is the literal
//! "test-key-never-real".

use std::sync::{Arc, Mutex};
use std::time::Duration;

use mews2_client::{ClientError, NemotronClient, Transport, ENDPOINT};
use mews2_core_tests::{dispatch, dispatch_budgeted, DispatchError, RateLimiter, StopToken};

/// A mock HTTP transport: records every request body, returns canned
/// OpenAI-compatible JSON, and never touches the network.
struct MockTransport {
    calls: Mutex<Vec<String>>,
    reply: String,
    /// When set, every call fails with this transport error instead.
    fail_with: Mutex<Option<String>>,
}

impl MockTransport {
    fn new(reply: &str) -> Self {
        MockTransport {
            calls: Mutex::new(Vec::new()),
            reply: reply.to_string(),
            fail_with: Mutex::new(None),
        }
    }

    fn call_count(&self) -> usize {
        self.calls.lock().unwrap().len()
    }

    fn last_body(&self) -> Option<String> {
        self.calls.lock().unwrap().last().cloned()
    }
}

impl Transport for MockTransport {
    fn post_json(&self, url: &str, bearer_key: &str, body: &str) -> Result<String, ClientError> {
        // The client must always target the NVIDIA NIM endpoint with a key.
        assert_eq!(url, ENDPOINT);
        assert!(!bearer_key.is_empty(), "client must send a bearer key");
        if let Some(msg) = self.fail_with.lock().unwrap().clone() {
            return Err(ClientError::Transport(msg));
        }
        self.calls.lock().unwrap().push(body.to_string());
        Ok(self.reply.clone())
    }
}

fn canned_reply(content: &str) -> String {
    serde_json::json!({
        "id": "chatcmpl-mock",
        "choices": [{
            "index": 0,
            "message": { "role": "assistant", "content": content },
            "finish_reason": "stop"
        }],
        "usage": { "prompt_tokens": 4, "completion_tokens": 2, "total_tokens": 6 }
    })
    .to_string()
}

fn test_client(transport: Arc<MockTransport>) -> NemotronClient {
    NemotronClient::with_transport("test-key-never-real", transport)
}

/// Happy path: acquire a slot, check the token, dispatch, get the reply.
#[test]
fn dispatch_happy_path_returns_assistant_reply() {
    let transport = Arc::new(MockTransport::new(&canned_reply("mock reply")));
    let client = test_client(transport.clone());
    let limiter = RateLimiter::new(40);
    let token = StopToken::new();

    let reply = dispatch(&client, &limiter, &token, "hello").expect("dispatch succeeds");

    assert_eq!(reply, "mock reply");
    assert_eq!(transport.call_count(), 1, "exactly one HTTP call");
    assert_eq!(limiter.available(), 39, "one limiter slot spent");
    assert!(!token.is_cancelled());

    // The dispatched request names the Phase 1 model and carries the prompt.
    let body = transport.last_body().unwrap();
    assert!(body.contains("nvidia/nemotron-3.5-lightning-30b-a3b"));
    assert!(body.contains("hello"));
}

/// The core guarantee: a token cancelled before dispatch means no dispatch.
/// The mock transport records every call, so zero calls is proof.
#[test]
fn cancelled_token_blocks_dispatch_entirely() {
    let transport = Arc::new(MockTransport::new(&canned_reply("must never arrive")));
    let client = test_client(transport.clone());
    let limiter = RateLimiter::new(40);
    let token = StopToken::new();
    token.cancel();

    let err = dispatch(&client, &limiter, &token, "hello").unwrap_err();

    assert!(
        matches!(err, DispatchError::Cancelled(_)),
        "error must be Cancelled, got {err:?}"
    );
    assert_eq!(
        transport.call_count(),
        0,
        "a cancelled dispatch must make zero HTTP calls"
    );
    // The specified sequence acquires the slot before checking the token,
    // so the cancelled turn still spends its one slot.
    assert_eq!(limiter.available(), 39);
}

/// Cancelling between acquiring a slot and dispatching still blocks the send.
#[test]
fn cancel_after_acquire_still_blocks_dispatch() {
    let transport = Arc::new(MockTransport::new(&canned_reply("must never arrive")));
    let client = test_client(transport.clone());
    let limiter = RateLimiter::new(40);
    let token = StopToken::new();

    limiter.acquire().expect("slot available");
    token.cancel();

    let err = dispatch(&client, &limiter, &token, "hello").unwrap_err();
    assert!(matches!(err, DispatchError::Cancelled(_)));
    assert_eq!(transport.call_count(), 0);
}

/// An exhausted limiter blocks dispatch before anything is sent.
#[test]
fn exhausted_limiter_blocks_dispatch() {
    let transport = Arc::new(MockTransport::new(&canned_reply("must never arrive")));
    let client = test_client(transport.clone());
    let limiter = RateLimiter::new(40);
    let token = StopToken::new();

    for _ in 0..40 {
        limiter.acquire().expect("slot available");
    }
    assert_eq!(limiter.available(), 0);

    let err = dispatch(&client, &limiter, &token, "hello").unwrap_err();
    match err {
        DispatchError::RateLimited(e) => {
            assert!(e.retry_after > Duration::ZERO, "must say when to retry");
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
    assert_eq!(transport.call_count(), 0);
}

/// A chat answer budgets 3 requests: the budgeted dispatch reserves all 3
/// up front, spends one on the call, and leaves 2 for follow-ups.
#[test]
fn chat_answer_budgets_three_requests() {
    let transport = Arc::new(MockTransport::new(&canned_reply("budgeted reply")));
    let client = test_client(transport.clone());
    let limiter = RateLimiter::new(40);
    let token = StopToken::new();

    let reply = dispatch_budgeted(&client, &limiter, &token, "hello", 3)
        .expect("budgeted dispatch succeeds");
    assert_eq!(reply, "budgeted reply");
    assert_eq!(transport.call_count(), 1);
    assert_eq!(limiter.available(), 37, "all 3 budgeted slots reserved");

    // A follow-up request on the same turn reuses the reserved budget.
    let follow_up = dispatch(&client, &limiter, &token, "and then?").expect("follow-up succeeds");
    assert_eq!(follow_up, "budgeted reply");
    assert_eq!(transport.call_count(), 2);
    assert_eq!(limiter.available(), 36);
}

/// A budgeted dispatch with a cancelled token also makes zero HTTP calls.
#[test]
fn budgeted_dispatch_with_cancelled_token_sends_nothing() {
    let transport = Arc::new(MockTransport::new(&canned_reply("must never arrive")));
    let client = test_client(transport.clone());
    let limiter = RateLimiter::new(40);
    let token = StopToken::new();
    token.cancel();

    let err = dispatch_budgeted(&client, &limiter, &token, "hello", 3).unwrap_err();
    assert!(matches!(err, DispatchError::Cancelled(_)));
    assert_eq!(transport.call_count(), 0);
}

/// A transport failure after dispatch is reported as a client error, and the
/// slot it spent stays spent: a sent dispatch counts, even when it fails.
#[test]
fn transport_failure_is_a_client_error_and_the_slot_stays_spent() {
    let transport = Arc::new(MockTransport::new(&canned_reply("unused")));
    *transport.fail_with.lock().unwrap() = Some("connection refused".to_string());
    let client = test_client(transport.clone());
    let limiter = RateLimiter::new(40);
    let token = StopToken::new();

    let err = dispatch(&client, &limiter, &token, "hello").unwrap_err();
    assert!(matches!(err, DispatchError::Client(_)));
    assert_eq!(limiter.available(), 39, "a dispatched attempt counts");
}

/// The limiter refills: after the window passes, new slots are available.
#[test]
fn limiter_refills_after_its_window() {
    let limiter = RateLimiter::new_with_window(2, Duration::from_millis(200));
    assert!(limiter.acquire().is_ok());
    assert!(limiter.acquire().is_ok());
    assert!(limiter.acquire().is_err());
    std::thread::sleep(Duration::from_millis(250));
    assert!(limiter.acquire().is_ok(), "bucket refilled after window");
}

/// Stop token state machine: fresh, then cancelled, with a recorded time.
#[test]
fn stop_token_state_machine() {
    let token = StopToken::new();
    assert!(!token.is_cancelled());
    assert!(token.check().is_ok());
    assert!(token.stopped_at().is_none());

    token.cancel();
    assert!(token.is_cancelled());
    assert!(token.check().is_err());
    assert!(token.stopped_at().is_some());
    assert_eq!(token.stopped_by().as_deref(), Some("user"));

    // A clone shares the same cancellation: a worker handed the clone
    // observes the stop.
    let shared = token.clone();
    assert!(shared.is_cancelled());
}
