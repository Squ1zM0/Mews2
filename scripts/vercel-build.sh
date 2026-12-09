#!/usr/bin/env bash
set -euo pipefail
# Vercel build: buildCommand must be <=256 chars, so logic lives here.
# Use the static musl trunk binary: the gnu build needs GLIBC_2.35,
# which the Vercel builder image does not provide.
cargo build --release --locked --bin swarm-thread --bin typing
if command -v trunk >/dev/null 2>&1; then
  echo "trunk already present ($(command -v trunk)); skipping download"
elif [ -x /tmp/trunk-bin/trunk ]; then
  echo "trunk already present (/tmp/trunk-bin/trunk); skipping download"
  export PATH="/tmp/trunk-bin:$PATH"
elif curl -fsSL https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-x86_64-unknown-linux-musl.tar.gz -o /tmp/trunk.tgz \
  && echo "a67f4054b249fe9acc5fabc25de1aebf19783aca3ad6ff64bf34d7da44d0ea20  /tmp/trunk.tgz" | sha256sum -c - \
  && mkdir -p /tmp/trunk-bin \
  && tar -xzf /tmp/trunk.tgz -C /tmp/trunk-bin \
  && /tmp/trunk-bin/trunk --version; then
  export PATH="/tmp/trunk-bin:$PATH"
else
  echo "Prebuilt trunk unavailable or failed to run; falling back to cargo install" >&2
  cargo install trunk --version 0.21.14 --locked
fi
rustup target add wasm32-unknown-unknown
cd ui/app
trunk build --release
