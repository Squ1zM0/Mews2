# mews2_vision — Nemotron 3.5 Super VL client

Server-side-only vision client for Mews2, the vision slot of the locked model
roster (MASTER.xml `model_roster`, decision d12).

- Model: `nvidia/nemotron-3.5-super-vl-120b-a12b`
- Endpoint: `https://integrate.api.nvidia.com/v1/chat/completions`
  (OpenAI-compatible, same as the text client)
- Job: image and video understanding. The router picks this client only for
  those jobs; chat and reasoning go to `mews2_client` (Lightning), code to
  the Laguna client.

## Structure

Mirrors `mews2_client` (`~/workspace/mews2/build/core/client/`): same
`ClientError` shape, same `StreamEvent`, same SSE parsing, same
`chat_completion_stream` returning a boxed stream. The difference is the
message content:

- Text-only messages serialize `content` as a plain string, exactly like the
  text client.
- Vision messages use multipart content: `ContentPart::Text` and
  `ContentPart::ImageUrl` parts. `Message::user_with_image(text, url)` is
  the common case; `Message::user_with_parts` takes any mix in order.
- `ContentPart::image_base64(mime, base64)` builds a data URI part.
- Video inputs are passed the same way, as `image_url` parts pointing at a
  video URL; the model reads them as frames.

## Key handling

The key comes from the `NVIDIA_API_KEY` environment variable only
(`VisionClient::from_env`, or `VisionClient::new(key)`). No key is hardcoded
and no key is written to any file. No live endpoint call is made by the tests;
all verification is unit tests (serialization, SSE parsing, missing-key
rejection).

## Budget and stop rules

This client shares the same 40 RPM budget as every other model client on the
one free key. Callers must claim a slot from the shared limiter before
dispatching, and must check the Mews2 stop token before calling
`chat_completion_stream`: a dispatch already sent cannot be recalled.

## Verify

Toolchain: Rust 1.100.1 at `~/workspace/mews2/build/toolchain/bin`.
Isolated `CARGO_HOME` at `.cargo-home/` in this crate (registry symlinked to
the shared cache) so checks do not contend with the shared package-cache
lock.

```sh
export PATH="$HOME/workspace/mews2/build/toolchain/bin:$PATH"
export CARGO_HOME="$PWD/.cargo-home"
cargo check --offline
cargo test --offline
```

Logs: `cargo-check.log`, `cargo-test.log`.
