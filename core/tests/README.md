# Mews2 core integration tests (C4)

Wires the three core crates together by their public interfaces and proves
the two properties the whole app depends on:

1. **Happy path**: acquire a limiter slot, check the stop token, dispatch,
   get the assistant reply back.
2. **Cancelled token blocks dispatch**: when the token is cancelled before
   dispatch, **zero HTTP calls** happen. The mock transport counts every
   call, so zero calls is proof, not assertion by absence.

## Layout

```
tests/
  Cargo.toml            # mews2_core_tests package
  src/lib.rs            # dispatch() and dispatch_budgeted(): the one dispatch path
  tests/integration.rs  # the integration tests, all HTTP mocked
  vendor/mews2_client/  # reference implementation of the C1 public interface
  vendor/mews2_limiter/ # reference implementation of the C2 public interface
  vendor/mews2_stop/    # reference implementation of the C3 public interface
```

## Public interfaces under test

- `NemotronClient::new(key)` from `mews2_client` (model
  `nvidia/nemotron-3.5-lightning-30b-a3b`, endpoint
  `https://integrate.api.nvidia.com/v1/chat/completions`).
- `RateLimiter::new(40)` with `acquire()` from `mews2_limiter`.
- `StopToken::new()` with `cancel()`, `is_cancelled()`, `check()` from
  `mews2_stop`.

## Vendor crates

The sibling crates C1–C3 had not landed when these tests were written, so
`vendor/` holds minimal reference implementations of exactly the specified
public interfaces. When the sibling crates land, repoint the three `path`
dependencies in `Cargo.toml` at `../client`, `../limiter`, and `../stop`
(or wherever they live) and delete `vendor/`. The tests do not change: they
only use the specified public interfaces.

## Dispatch order

`dispatch()` is acquire slot, then check token, then dispatch, exactly as
specified. A cancelled turn still spends the one slot it acquired before the
token check; the property that matters, that a cancelled token never
dispatches, holds either way, and the tests assert both facts.

## Budgets (MASTER.xml `request_budget`)

- One chat answer: 3 requests at most. `dispatch_budgeted(..., 3)` reserves
  all 3 up front.
- One scheduled check: 3. One feed run: 5. One ideas refresh: 5.

## Run

```sh
cargo check --offline -p mews2_client   # default features: verifies the real transport compiles
cargo check --offline                    # whole workspace, light
cargo test --offline --workspace         # all unit tests plus the integration tests
```

The `real-transport` feature on `mews2_client` (on by default) gates the
ureq HTTPS transport. The test crate depends on it with
`default-features = false`, which is load-bearing: without it, the dependency
edge re-enables the default features (and with them the whole TLS stack:
ureq, rustls, ring, webpki, idna, icu) even under
`cargo test --no-default-features`, because Cargo unifies features across
the dependency edge. With it, the test binaries link only serde and
serde_json. The integration tests only ever use mock transports, and the real
transport is verified separately by `cargo check -p mews2_client`, which
selects the crate as a top-level package so its default features apply.
`NemotronClient::new(key)` keeps the same interface in both builds; without
the feature it fails loudly on dispatch instead of silently pretending.

All HTTP is mocked. No test calls the real NVIDIA endpoint, and no real API
key appears anywhere (the tests use the literal `test-key-never-real`).

## Verified

- `cargo check` and `cargo test` pass; see `check-and-test.log` in this
  directory for the captured output.
