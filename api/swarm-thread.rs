//! GET /api/swarm-thread — the Mews2 Swarm live thread feed.
//!
//! Plain-file entrypoint for the Vercel Rust runtime (one file, one
//! function, one [[bin]] in the root Cargo.toml — the documented
//! shape). It delegates to the same handler the catch-all dispatcher
//! would call, so there is one implementation in
//! `crates/swarm/src/bin/swarm_thread.rs`.
//!
//! Why this file exists: the catch-all `api/[...route].rs` never
//! served live — requests to /api/* fell through to the SPA shell
//! (verified live Dec 7, 2026 22:16 MST: /api/swarm/thread returned
//! index.html, 2,714 bytes). The bracket filename is the prime
//! suspect for the runtime never mapping it to a function, so the
//! swarm feed gets a plain name the runtime unambiguously maps.
//! The Vercel build also prebuilds this binary explicitly
//! (`cargo build --release --bin swarm-thread` in vercel.json's
//! buildCommand), so the function exists even if the runtime's own
//! build step is suppressed by the custom build command.
//!
//! The handler itself fetches the private thread server-side with
//! `GITHUB_READ_TOKEN` and returns every entry as JSON. No token
//! value ever reaches the browser.

#![allow(dead_code)]
#![allow(unused_imports)]

#[path = "../crates/swarm/src/bin/swarm_thread.rs"]
mod swarm_thread_bin;

use vercel_runtime::{run, service_fn, Error};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(swarm_thread_bin::handler)).await
}
