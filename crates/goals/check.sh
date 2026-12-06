#!/bin/sh
# Verify the goals API crate compiles. Captures output to check.log and
# reports the exit code; never pipe the build through tail.
# Uses the local toolchain assembled in ./toolchain and a private
# CARGO_HOME so the check does not contend with other agents on the
# shared registry lock.
set -u
cd "$(dirname "$0")"
export PATH="$HOME/workspace/mews2/build/api/goals/toolchain/rustc/bin:$PATH"
export CARGO_HOME="$HOME/workspace/mews2/build/api/goals/.cargo-home"
export CARGO_NET_RETRY=10
cargo check > check.log 2>&1
code=$?
echo "cargo check exit code: $code"
if [ "$code" -ne 0 ]; then
  echo "FAILED - see check.log"
else
  echo "OK"
fi
exit "$code"
