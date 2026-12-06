# Mews2 goals API routes

Rust Vercel Functions implementing the goals routes from
`MASTER.xml` `api_surface`, over the `goals` and `goal_entries`
tables in `data_model`.

## Routes

| Handler | Route | Behaviour |
| --- | --- | --- |
| `api/goals.rs` | `GET /api/goals` | List the caller's goals, tracking first, newest first inside a status. `?status=tracking\|completed\|all`, `?include_entries=true`. |
| `api/goals.rs` | `POST /api/goals` | Create a goal. Body: `{ "title", "description"?, "parent_goal_id"? }`. Exactly one level of subgoals: a parent that is itself a subgoal is rejected with 400. |
| `api/goal_entries.rs` | `POST /api/goals/{id}/entries` | Log a dated progress entry. Body: `{ "entry" }`. |
| `api/goal_complete.rs` | `POST /api/goals/{id}/complete` | Complete a goal, or reopen it with `{ "reopen": true }`. Completing stamps `completed_at`, reopening clears it. History is kept, nothing is deleted. Idempotent. |

## Rules enforced

- Every route requires a Supabase Auth session. The Bearer JWT is
  verified against Supabase Auth (`/auth/v1/user`); missing or invalid
  sessions get 401.
- All Supabase access goes through PostgREST with the **user's JWT**
  and the anon key, so Row Level Security restricts every row to its
  owner. A goal belonging to another user reads as 404, never as data.
- The service role key is never used here and never leaves the server.
- Functions are stateless. All state lives in Supabase.
- No LLM calls happen on these routes, so the 40 RPM limiter and stop
  token do not apply here; they apply to chat and idea-build routes.

## Environment (Vercel env vars, server-side only)

- `SUPABASE_URL`
- `SUPABASE_ANON_KEY`

## Deploy layout

Vercel convention is one handler per file in `api/`. This crate keeps
that layout: each `[[bin]]` in `Cargo.toml` points at its `api/*.rs`
file, so the crate root deploys as-is with the `api/` directory in
place. Shared code lives in `src/lib.rs`.

## vercel_runtime 2.4.1 API, as actually shipped

Checked against the crate source, because the documented pattern
turned out to be wrong: `vercel_runtime` v2 does NOT export `Body`
or `StatusCode` at the root, and its `Request` is
`hyper::Request<hyper::body::Incoming>`, a streaming body, not a
buffered enum. The real pattern is:

- `run(service_fn(handler))` with
  `handler: async fn(Request) -> Result<Response<ResponseBody>, Error>`.
- `Response` is `hyper::Response`, re-exported at the crate root;
  the body type is `ResponseBody`, built with
  `ResponseBody::from(string)`.
- Status codes are plain `u16` literals (`.status(200)`).
- The request body must be collected first
  (`http_body_util::BodyExt::collect()`), then decoded. See
  `split_request` in `src/lib.rs`.
- `cargo check` verified this against vercel_runtime v2.4.1 on
  Dec 5, 2026: exit 0, no warnings.

## Verify

```sh
./check.sh   # runs cargo check, captures output to check.log
```

`cargo check` must exit 0. The check compiles the code only; it does
not call Supabase or any live service.
