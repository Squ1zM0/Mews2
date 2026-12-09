#!/usr/bin/env bash
set -euo pipefail
# Vercel build: buildCommand must be <=256 chars, so logic lives here.
cargo build --release --bin swarm-thread --bin typing
if curl -fsSL https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-x86_64-unknown-linux-gnu.tar.gz -o /tmp/trunk.tgz \
  && echo "f2b4680cd239693a646a2795e4633c625328d7b2a044fbe749fa3a2fe9e7036b  /tmp/trunk.tgz" | sha256sum -c - \
  && mkdir -p /tmp/trunk-bin \
  && tar -xzf /tmp/trunk.tgz -C /tmp/trunk-bin; then
  export PATH="/tmp/trunk-bin:$PATH"
else
  cargo install trunk --version 0.21.14 --locked
fi
rustup target add wasm32-unknown-unknown
cd ui/app
trunk build --release
