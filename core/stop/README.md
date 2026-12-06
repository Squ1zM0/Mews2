# mews2_stop

Stop token for Mews2. Implements `stop_token_design` from
`~/workspace/mews2/MASTER.xml`.

## Rule

Stop is a first-class server-side token, not a UI hint. One token per unit
of work: one per chat turn, one per schedule run, one per subagent, one per
browser task.

## API

- `StopToken::new(work_id, kind)` — creates the token in `cancelled = false`.
- `token.cancel(stopped_by)` — sets `cancelled = true`, records `stopped_by`,
  `stopped_at` (unix seconds), and reason `"stopped by user request"`.
  Idempotent: the first stop's record is kept.
- `token.is_cancelled()` — reads the flag.
- `token.check()` — the gate. Call BEFORE every dispatch, never during:
  before each LLM request, before each connector call, before each checkout
  submission, before each send. Returns `Err(Stopped)` when cancelled.
  A dispatch already sent is NOT recalled; it completes, its cost counts,
  its effect stands. Stop prevents the next step only. This is the point of
  no return, determined Dec 5, 2026.
- `token.terminal_state(finished_ok)` — `Cancelled` when cancelled, even if
  the worker finished its current step at the same moment. Cancelled is a
  distinct terminal state from `Completed`, `Failed`, and `TimedOut`.
- `token.snapshot()` / `StopToken::restore(snapshot)` — plain-data snapshot
  for persisting the token to Supabase so a stop survives a function
  restart, a VM replacement, and a closed browser tab.

## Timeout

Timeout is a real stop path: an approval that times out is recorded as
`timed_out`, not as a denial, and the gated action does not run. See
`TerminalState::TimedOut`.

## Verify

```sh
cargo check
cargo test
```

Capture output to a file and check the exit code; never pipe through a
tool that masks failure.

## Note

The local Rust toolchain was broken at build time (the stable toolchain
directory contained only `lib`, no `bin`), so it was reinstalled with
`rustup toolchain install stable` before verification. See `verify.log`.
