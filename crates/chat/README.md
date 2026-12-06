# Mews2 chat and memory API routes

Micro-builder D1. Implements the chat and memory routes from
`MASTER.xml` api_surface, as Rust Vercel Functions with `vercel_runtime`
v2, tokio, stateless, all state in Supabase.

## Routes and binaries

| Route | Binary | File |
| --- | --- | --- |
| POST /api/chat | `chat` | src/bin/chat.rs |
| GET /api/chats | `chats-list` | src/bin/chats_list.rs |
| POST /api/chats | `chats-create` | src/bin/chats_create.rs |
| POST /api/chats/{id}/archive | `chats-archive` | src/bin/chats_archive.rs |
| POST /api/chats/{id}/unarchive | `chats-unarchive` | src/bin/chats_unarchive.rs |
| DELETE /api/chats/{id} | `chats-delete` | src/bin/chats_delete.rs |
| GET /api/memory | `memory-list` | src/bin/memory_list.rs |
| POST /api/memory | `memory-create` | src/bin/memory_create.rs |

Vercel file routing: place each binary's source under `api/` in the
deployed repo (`api/chat.rs`, `api/chats.rs`,
`api/chats/[id]/archive.rs`, and so on). The `{id}` segment is read from
the `id` query parameter by `chat_id_from_query` in the shared library.

## Rules enforced in every handler

- A Supabase Auth session is required. The user id comes only from the
  verified JWT, never from the request body. Every Supabase call sends
  the user's own JWT so RLS enforces ownership.
- POST /api/chat checks the stop token and claims 3 rate-limit slots
  (one chat answer budget) before the send, records the user message
  with its fingerprint BEFORE the LLM dispatch, checks the stop token
  again immediately before dispatch, then streams the Nemotron reply as
  server-sent events. A stop mid-stream ends the stream with a
  `cancelled` event; the partial reply is still saved.
- Fingerprints are SHA-256 over chat id, role, and body, recorded before
  a send. A duplicate message in the same chat is rejected with 409
  before any LLM request is dispatched.
- Archive is hide, not delete. Delete is hard and irreversible; the
  client must confirm before calling. The main chat cannot be archived
  or deleted; the database trigger enforces this too.
- Memory corrections supersede: POST /api/memory with `supersedes`
  marks the old fact superseded by the new row. History is kept.
- No route calls the NVIDIA endpoint from the browser. The key comes
  from the `NVIDIA_API_KEY` environment variable and never leaves the
  server. No route exposes a key.

## Environment

- `SUPABASE_URL`
- `SUPABASE_ANON_KEY`
- `NVIDIA_API_KEY`

No defaults, no hardcoded values, no real secrets in this directory.

## Required tables, now in the data model

`rate_limit_events` (one row per dispatched request, limiter counts
the last 60 seconds) and `stop_tokens` (one row per unit of work,
`cancelled` set by the stop call) are defined by the migrations in
`build/data/runtime/` (001 and 002), folded in Dec 5, 2026
(integration I2). `sql/required_tables.sql` is the original definition
they were folded from and is now a historical reference only. Until
the migrations are applied, the limiter and stop-token checks fail
with an upstream error instead of silently running without a limit or
a stop.

## Relationship to the S3 core crate

Converged Dec 5, 2026 (integration I2). The limiter and stop-token
modules here are Supabase-backed adapters for the canonical S3 core
crates, linked as path dependencies (`mews2_limiter`,
`mews2_stop`): budgets and the 40-per-minute ceiling come from
`BudgetKind` and `DEFAULT_LIMIT_PER_MINUTE`, grant/queue decisions go
through `AcquireOutcome`, and the stop gate is the canonical
`StopToken::check()` restored from the Supabase row. The canonical
in-memory `RateLimiter` is deliberately not the store: a stateless
function cannot hold the count across invocations, so the Supabase
table is the store. Do not run two limiters against different tables.

## Verify

```sh
cargo check > /tmp/mews2-chat-check.log 2>&1; echo $?
cargo test >> /tmp/mews2-chat-check.log 2>&1; echo $?
```

Build output goes to a file and the exit code is checked, never piped
through a tool that masks failure. A build that does not compile is not
done.
