# mews2_client

Server-side-only Nemotron 3.5 Lightning client for Mews2.

- Endpoint: `https://integrate.api.nvidia.com/v1/chat/completions`
  (OpenAI-compatible, SSE streaming)
- Model: `nvidia/nemotron-3.5-lightning-30b-a3b` — the sole Phase 1 model,
  decided Dec 5, 2026. Do not silently switch variants.
- Key: read from the `NVIDIA_API_KEY` environment variable (Vercel env var
  in production). Never put a real key in code, files, or chat.

## API

```rust
let client = NemotronClient::from_env()?;
let request = ChatRequest::new(vec![Message::user("Hello")]);
let mut stream = client.chat_completion_stream(request).await?;
while let Some(event) = stream.next().await {
    match event? {
        StreamEvent::Content(text) => print!("{text}"),
        StreamEvent::Finished(_) => break,
    }
}
```

## Rules this crate enforces

- Server-side only. Do not compile for a wasm/browser target; the key
  must never reach a browser.
- `chat_completion_stream` only starts the request. Callers must check the
  Mews2 stop token BEFORE calling it: a dispatch already sent cannot be
  recalled.
- Every request counts against the 40 RPM budget (requests, not tokens).
  The limiter lives in the sibling `mews2_limiter` crate, not here.

## Verify

```sh
cargo check > /tmp/mews2-client-check.log 2>&1; echo $?
cargo test > /tmp/mews2-client-test.log 2>&1; echo $?
```

Tests are pure unit tests (SSE parsing, request building, key handling).
No test calls the real NVIDIA endpoint.
