# mews2_router

Model router for Mews2. One specialist model per capability (MASTER.xml
`model_roster`, decision d12, locked Dec 5, 2026 by Freddy). The agent
routes each call to the model built for that job; this crate is the single
place that decision lives.

## Routing table

| Task | Route | Client crate | Model |
| ---- | ----- | ------------ | ----- |
| `Chat` | `Text` | `mews2_client` | `nvidia/nemotron-3.5-lightning-30b-a3b` |
| `Code` | `Coding` | `mews2_coding` | `poolside/laguna-xs-2.1` |
| `Vision` | `Vision` | `mews2_vision` | `nvidia/nemotron-3.5-super-vl-120b-a12b` |
| `Embed` | `Embed` | `mews2_embed` | `nvidia/nemotron-3.5-embed-8b` |
| `Video` | not implemented | — | Cosmos3 Nano, waits on one live 200 with Freddy's key |
| `HeavyReasoning` | not implemented | — | Nemotron 3 Ultra, Phase 2 opt-in only |

## Dispatch rules

Every dispatch goes through `Router::prepare` first, in this order:

1. **Stop token** — a cancelled turn returns `RouterError::Cancelled`
   and claims no limiter slot.
2. **Route** — an unimplemented task returns
   `RouterError::NotImplemented` and claims no limiter slot.
3. **Limiter** — claim the turn's budget from the shared 40 RPM limiter;
   a queued or degraded outcome returns `RouterError::RateLimited`.

Only then is the request sent. A dispatch already sent is not recalled;
the stop token prevents the *next* dispatch, per MASTER.xml
`stop_token_design`.

## Key handling

The key comes from the `NVIDIA_API_KEY` environment variable only
(`Router::from_env`). Never hardcode a key, never put one in a file.
No live endpoint is called by the tests in this crate.

## Verify

```sh
export PATH="$HOME/workspace/mews2/build/toolchain/bin:$PATH"
export CARGO_HOME="$PWD/.cargo-home"
cargo check --offline
cargo test --offline
```

Both must exit 0. The tests cover the routing table, model ids, the
unimplemented variants, the prepare gate order (cancelled beats a
saturated limiter, unimplemented claims no slot, a granted prepare
claims the turn budget), and the empty-key rejection. The happy-path
dispatch (gates pass, request actually sent) is intentionally not tested
here: it would need a real key and a live endpoint, and the four client
crates already unit-test their own request building and SSE parsing.
