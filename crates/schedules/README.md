# Mews2 schedules API routes

Rust Vercel Functions for the six schedules routes in MASTER.xml
`api_surface`. One binary per route; each maps to a file under `api/` in
the deployed repo.

Verified against vercel_runtime 2.4.1 (Dec 5, 2026): the crate's root
exports `Request` (a hyper Request with a streaming `Incoming` body),
`Response` (hyper's Response), `ResponseBody`, `Error`, `run`, and
`service_fn`. There is no `Body` or `StatusCode` in its root;
`StatusCode` comes from the `http` crate, and the request body is read
with `http_body_util::BodyExt::collect()`. Each binary's `main` runs
`run(service_fn(handler))`, because `run` takes a Tower service, not a
bare handler function.

| Binary | Route | Behaviour |
|---|---|---|
| `schedules-list` | GET /api/schedules | Lists the caller's schedules, optional `?status=` and `?enabled=` filters, soonest next run first |
| `schedules-create` | POST /api/schedules | Creates a cron, hook, reminder, or single-fire runonce. Next run is computed strictly after now |
| `schedules-enable` | POST /api/schedules/{id}/enable | Re-enables a paused recurring schedule at its next occurrence. No immediate fire, no backfill. A consumed runonce returns 409 |
| `schedules-disable` | POST /api/schedules/{id}/disable | Pauses a schedule; `next_run_at` is cleared until re-enable |
| `schedules-stop` | POST /api/schedules/{id}/stop | Cancels the live run: run becomes `cancelled`, schedule `last_status` becomes `cancelled` with error_text "stopped by user request", owner notified. A runonce stopped mid-run is consumed (enabled=false, next_run_at=null). A recurring schedule keeps its next run |
| `schedules-run` | POST /api/schedules/{id}/run | Starts a run once now: creates a `schedule_runs` row in `running` state. The worker executes the body and checks the stop token before every dispatch |

## Rules (from MASTER.xml)

- Every route requires a Supabase Auth session. The JWT is verified against
  `/auth/v1/user` and passed through to PostgREST so RLS applies as the
  caller. No session, no data.
- All state is in Supabase (`schedules`, `schedule_runs`). Functions are
  stateless; nothing lives in function memory.
- `cancelled` is a distinct terminal state from `completed`, `failed`, and
  `timed_out`. Steps finished before a stop stand; a dispatch already sent
  is not recalled.
- Schedule text is either an interval (`every 1h`, `every 30m`, `every 1d`)
  or a 5-field cron expression (`30 8 * * *`). Next occurrence is always
  strictly after now.

## Notes and known limits

- `kind` in the data model lists cron, hook, and reminder. This module
  also accepts `runonce` as a fourth kind, because the stop-token design
  in MASTER.xml defines runonce semantics (a runonce stopped mid-run does
  not resume). A runonce is a single ISO timestamp as its schedule text.
- Owner notification on stop is recorded on the `schedule_runs` row
  (result summary) and on the `schedules` row (error_text). The data
  model has no chat column on `schedules`, so there is no chat to post
  into yet; when a `chat_id` column is added by a later migration, the
  stop handler should also insert a system message there.
- The API layer never executes a schedule body. `schedules-run` creates
  the run record; the worker executes it. That is what makes a manual run
  stoppable.

## Verify

```sh
cargo check
cargo test
```

Environment needed at runtime (never in code): `SUPABASE_URL`,
`SUPABASE_SERVICE_ROLE_KEY`.
