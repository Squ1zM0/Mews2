//! POST /api/typing — record one member's typing signal.
//!
//! Plain-file entrypoint for the Vercel Rust runtime (one file, one
//! function, one [[bin]] in the root Cargo.toml — the documented
//! shape, same as api/swarm-thread.rs). It delegates to the handler
//! in `crates/swarm/src/bin/typing.rs`, so there is one
//! implementation. The Vercel build prebuilds this binary explicitly
//! (`cargo build --release --bin typing` in vercel.json's
//! buildCommand), so the function exists even if the runtime's own
//! build step is suppressed by the custom build command.

#![allow(dead_code)]
#![allow(unused_imports)]

#[path = "../crates/swarm/src/bin/typing.rs"]
mod typing_bin;

use vercel_runtime::{run, service_fn, Error};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(typing_bin::handler)).await
}
