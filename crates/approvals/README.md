# Mews2 approvals and activity API (D4)

Rust Vercel Functions, `vercel_runtime` v2 (2.4.1, hyper-based), tokio,
stateless. All state in Supabase Postgres. Source of truth:
`~/workspace/mews2/MASTER.xml`, sections `api_surface` and `data_model`.

Handlers are `async fn(Request) -> Result<Response<serde_json::Value>,
Error>` and run with `run(service_fn(handler))`. `Request` is
`hyper::Request<hyper::body::Incoming>`; the POST body is collected with
`http_body_util::BodyExt`. `StatusCode` comes from `hyper`, not from
`vercel_runtime`.

## Routes

| Binary | Vercel route | Method | What it does |
|---|---|---|---|
| `approvals` | `api/approvals.rs` | GET | List pending and recent approvals, outcome and age. Pending first, newest first. `?status=` filters, `?limit=` caps (default 20, max 100). |
| `decide` | `api/approvals/decide.rs` | POST | Decide a pending approval. Body `{ "decision": "approve" \| "deny" \| "allow_once" \| "allow_always" }`, id as `?id=...` or in the body. |
| `activity` | `api/activity.rs` | GET | Activity log: recent schedule runs, approval decisions, and assistant replies, combined newest first. `?limit=` caps (default 20, max 100). |

## Rules enforced

- Every route requires a Supabase Auth session: `Authorization: Bearer
  <access token>`, validated server-side against `GET /auth/v1/user`.
  No session returns 401. Every query is scoped with
  `user_id=eq.<id>` on top of RLS.
- Timeout is a real terminal state, not a denial. A pending approval
  whose `expires_at` has passed is transitioned to `timed_out` the first
  time it is listed or decided, and the gated action does not run.
  Deciding an already decided approval returns 409. An approval that
  does not exist or is not owned by the caller returns 404.
- `approve` and `allow_once` both set status `approved` with scope
  `once`; `allow_always` sets status `approved` with scope `always`,
  so the same action does not ask again. `deny` sets status `denied`.
- A cancelled schedule run appears in activity as `cancelled`, never
  as `completed`.

## Environment (Vercel env vars only, never in code)

- `SUPABASE_URL`
- `SUPABASE_ANON_KEY` (auth check)
- `SUPABASE_SERVICE_ROLE_KEY` (server-side PostgREST, never in the browser)

## Verify

```sh
cargo check --all-targets > /tmp/mews2-approvals-cargo-check.log 2>&1; echo $?
```

## Files

- `Cargo.toml` — package `mews2-approvals`, lib plus three binaries.
- `src/lib.rs` — JSON response helpers.
- `src/types.rs` — Approval, Decision, ActivityEntry, ScheduleRunRow.
- `src/auth.rs` — Bearer token validation against Supabase Auth.
- `src/store.rs` — PostgREST client (list/get/decide/timeout, runs, messages).
- `src/bin/approvals.rs` — GET /api/approvals.
- `src/bin/decide.rs` — POST /api/approvals/{id}/decide.
- `src/bin/activity.rs` — GET /api/activity.
