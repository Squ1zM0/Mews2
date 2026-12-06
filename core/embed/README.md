# mews2_embed

Server-side-only Nemotron 3.5 Embed 8B client for Mews2 (NVIDIA NIM,
OpenAI-compatible embeddings endpoint).

- Model: `nvidia/nemotron-3.5-embed-8b` (locked roster slot, decision d12)
- Endpoint: `https://integrate.api.nvidia.com/v1/embeddings`
- Key: `NVIDIA_API_KEY` env var only. Never hardcoded, never in files,
  never logged. No key exists in this build environment.

## Use

```rust
use mews2_embed::EmbedClient;

let client = EmbedClient::from_env()?;
// One vector per input, in request order. Claims one request from the
// shared 40 RPM limiter; check the stop token before dispatch.
let vectors: Vec<Vec<f32>> = client.embed(vec!["hello".into(), "world".into()]).await?;
let one: Vec<f32> = client.embed_one("hello").await?;
// With input_type ("query" for search queries, "passage" for indexed text):
let vectors = client
    .embed_request(EmbedRequest::new(vec!["q".into()]).with_input_type("query"))
    .await?;
```

## Rules

- Server-side only. Never compile for a wasm/browser target.
- Single and batch inputs share one request shape (input always an array).
- Response rows are reordered by `index` so output order matches input order.
- Empty input list or empty/blank texts are rejected client-side
  (`EmbedError::EmptyInput`) with no dispatch.
- The caller claims a limiter slot and checks the stop token before
  dispatch; a dispatch already sent cannot be recalled.

## Verify

Toolchain: Rust 1.100.1 at `~/workspace/mews2/build/toolchain/bin`.
Isolated `CARGO_HOME` in this crate (`.cargo-home`, registry symlinked to
the shared cache). No live endpoint is called; verification is unit
tests only.

```sh
export PATH="$HOME/workspace/mews2/build/toolchain/bin:$PATH"
export CARGO_HOME="$PWD/.cargo-home"
cargo check --offline
cargo test --offline
```

Logs: `cargo-check.log`, `cargo-test.log` in this directory.
