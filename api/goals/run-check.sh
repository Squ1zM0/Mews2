#!/bin/sh
# Run cargo check for the goals API crate with a private CARGO_HOME so the
# check does not contend with other agents on the shared registry lock.
# Output goes to check.log; the exit code is appended there too.
cd "$(dirname "$0")"
export PATH="$HOME/workspace/mews2/build/api/goals/toolchain/rustc/bin:$PATH"
export CARGO_HOME="$HOME/workspace/mews2/build/api/goals/.cargo-home"
export CARGO_NET_RETRY=10
cargo check > check.log 2>&1
echo "cargo check exit: $?" >> check.log
