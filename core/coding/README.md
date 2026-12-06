# mews2_coding

Server-side-only Poolside Laguna XS 2.1 coding client for Mews2.

- Crate: `mews2_coding`
- Model: `poolside/laguna-xs-2.1` (coding specialist, locked roster Dec 5, 2026, decision d12)
- Endpoint: `https://integrate.api.nvidia.com/v1/chat/completions` (NVIDIA NIM, OpenAI-compatible)
- Key: `NVIDIA_API_KEY` env var only, never hardcoded, never in files. No real key exists yet.
- Structure mirrors `mews2_client` (Nemotron Lightning) exactly: `LagunaClient::new(key)` / `LagunaClient::from_env()`, async `chat_completion_stream` returning SSE `StreamEvent`s (`Content` / `Finished`), same `Message` / `ChatRequest` / `ClientError` shapes.

## Rules

- Server-side only; never compile for a wasm/browser target.
- Callers must check the Mews2 stop token before dispatch and claim a slot from the shared 40 RPM limiter first. Laguna shares the same budget as Lightning; adding models does not add budget.
- The live endpoint is never called by tests; all verification is unit tests (request serialization, SSE parsing, missing-key rejection).

## Verify

Toolchain: Rust 1.100.1 at `~/workspace/mews2/build/toolchain/bin`, isolated `CARGO_HOME` inside this crate directory (`.cargo-home`, registry symlinked to the shared cache).

```sh
export PATH="$HOME/workspace/mews2/build/toolchain/bin:$PATH"
export CARGO_HOME="$PWD/.cargo-home"
cargo check --offline
cargo test --offline
```

Logs: `cargo-check.log`, `cargo-test.log`.
