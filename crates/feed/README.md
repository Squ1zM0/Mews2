# Mews2 feed / ideas / settings API (micro-builder D6)

Rust Vercel Functions for the feed, ideas, and settings routes from
`~/workspace/mews2/MASTER.xml` (`api_surface`). Stateless; all durable
state lives in Supabase Postgres; every route requires a Supabase Auth
session.

## Routes (one handler binary per route, Vercel `api/` style)

| Binary | Route |
|---|---|
| `feed` | `GET /api/feed` — list feed posts, newest first, with the current brief |
| `feed_brief` | `POST /api/feed/brief` — edit the feed brief |
| `ideas` | `GET /api/ideas` — list open idea cards |
| `ideas_build` | `POST /api/ideas/{id}/build` — build the chosen idea as a background job |
| `settings` | `GET /api/settings` — read the user's settings |

## Brief semantics (from MASTER.xml, probe p15)

The feed prompt is one plain text per user, stored in `feed_briefs`
(one row per user: `user_id`, `prompt`, `version`, `updated_at`).
A real text change starts a fresh feed generation: the handler bumps
`version` and inserts a row into `feed_generations`
(`status = queued`). Re-saving the identical text changes nothing and
starts nothing; the handler returns `changed: false` and no generation
row is created. Published posts never rewrite.

`feed_briefs` and `feed_generations` are additions to the data model
in MASTER.xml, required because the brief itself needs durable
storage; both carry `user_id` and are RLS-restricted to their owner,
same rule as every other table.

## Idea build semantics (from MASTER.xml, probes p13/p15)

An idea build runs as a background job under the same 40 RPM limiter.
A Vercel Function cannot run a long background job, so the handler
does not build inline: it marks the idea `status = built` is NOT set
here; instead it inserts a row into `idea_builds`
(`id`, `idea_id`, `user_id`, `status = queued`, `created_at`) and
returns `202` with the build id. The background worker (Vercel Cron,
same limiter) picks queued builds up, spends its LLM budget against
the 40 RPM limiter, and updates the idea to `built` when done. Building
an idea that is already `built`, `retired`, or `dismissed` is rejected
with `409`.

## Auth

Every handler reads `Authorization: Bearer <supabase access token>`,
calls `GET {SUPABASE_URL}/auth/v1/user` with it, and uses the returned
user id for every query. No token, an invalid token, or a token for
another user means `401`. The service role key (`SUPABASE_SERVICE_ROLE_KEY`)
is used server-side only for PostgREST calls and never leaves the
function. No key is ever sent to the browser.

## Environment

- `SUPABASE_URL`
- `SUPABASE_SERVICE_ROLE_KEY`
- `SUPABASE_ANON_KEY` (not used by these handlers; listed for completeness)

No real values are stored in this directory. See `.env.example`.

## Verify

```
cargo check > check.log 2>&1; echo $?
```

Exit code must be 0. `cargo test` runs the brief-change unit tests
(no network, no Supabase).
