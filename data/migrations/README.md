# Mews2 data migrations: order and how to apply them

Source of truth for the schema: `~/workspace/mews2/MASTER.xml`, section
`data_model` (17 tables). Assembled Dec 5, 2026 from the five
micro-builder groups in `build/data/` (`core`, `goals`, `schedules`,
`content`, `runtime`) into one flat, globally numbered sequence, so the
apply order is the filename order and nothing else.

Every migration file carries its own RLS policies and explicit grants in
the same file. No migration ever grants `ALL` to `anon` or
`authenticated`. Standing rule (AGENTS.md, 2026-10-30): `REVOKE ALL`
from `anon` and `authenticated` first, then `ENABLE ROW LEVEL SECURITY`
with owner-only policies (`auth.uid() = user_id`), then grants only what
each role needs. Anon gets nothing. Service role access is server-side
only, never from the browser, never in a shipped bundle.

## Apply order

Apply the files in filename order. The order exists because of foreign
keys: every table references `users`, `goal_entries` references `goals`,
and `schedule_runs` references `schedules`.

| File | Table | Group (was `build/data/...`) |
| --- | --- | --- |
| `001_users.sql` | `users` | core |
| `002_chats.sql` | `chats` | core |
| `003_messages.sql` | `messages` | core |
| `004_memory.sql` | `memory` | core |
| `005_people.sql` | `people` | goals |
| `006_goals.sql` | `goals` | goals |
| `007_goal_entries.sql` | `goal_entries` | goals |
| `008_schedules.sql` | `schedules` | schedules |
| `009_schedule_runs.sql` | `schedule_runs` | schedules |
| `010_approvals.sql` | `approvals` | schedules |
| `011_files.sql` | `files` | content |
| `012_artifacts.sql` | `artifacts` | content |
| `013_connectors.sql` | `connectors` | content |
| `014_feed_posts.sql` | `feed_posts` | content |
| `015_ideas.sql` | `ideas` | content |
| `016_rate_limit_events.sql` | `rate_limit_events` | runtime |
| `017_stop_tokens.sql` | `stop_tokens` | runtime |

Notes on the groups:

- `people` was built in the goals group (B2), not core, even though it
  only references `users`. The seed README in `build/data/` listed it
  under core; that was a doc error, corrected here.
- The runtime group (016-017) was folded into the data model Dec 5,
  2026 (integration I2). Before that the two tables lived only in the
  chat crate at `api/chat/sql/required_tables.sql`; that file is kept in
  the crate as a historical reference, these migrations are the
  definition. `stop_tokens` carries the I2 extension columns
  `stopped_by`, `stopped_at`, and `reason`.
- `messages` ownership is inherited from the parent chat, not a direct
  `user_id` policy. `goal_entries` carries its own `user_id` plus a
  trigger rejecting entries whose goal belongs to a different user.
- `chats` enforces exactly one main chat per user (partial unique
  index) and a trigger blocks archiving or deleting a main chat in the
  database, not only in the app.
- `approvals` also carries the decision d15 voice-authorization fields
  (Freddy, Dec 5, 2026): `voice_snippet_url`, `grant_scope` (`one_time`
  / `standing`), `scope_text`, `granted_for`, `revoked_at`, all
  nullable, plus a partial index `approvals_standing_idx` for live
  standing grants. The snippet is recorded only at the authorization
  moment, as legal evidence of consent; no other call audio is
  recorded.

## How to apply

Local or throwaway project only, with the Supabase CLI or the SQL editor:

```sh
# From the repo root, in filename order, e.g.:
psql "$DATABASE_URL" -f data/migrations/001_users.sql
psql "$DATABASE_URL" -f data/migrations/002_chats.sql
# ... continue through 017_stop_tokens.sql
```

Rules:

- Never apply migrations to the VPT project or the MOTDH project. Mews2
  gets its own new Supabase project (MOTDHVAC account, separate project).
- Never apply with a key pasted into chat or into a file. Keys live in
  Vercel env vars or the local `.env` (gitignored), never in the repo.
- If a migration fails halfway, do not re-run it blindly. Read the error,
  fix the file, and re-run from the failed file. Every migration is
  written to be safe to re-run where possible (`IF NOT EXISTS`).
- After all 17 are applied, run the seed in `../seed/`
  (`001_seed_fake_data.sql`), then run the RLS verification checklist in
  `../seed/RLS-CHECKLIST.md`. A migration set is not done until the
  second-user isolation test passes.

## Verification performed on these files

- Each file read back in full by its builder and checked: every `CREATE
  TABLE` has a primary key, every `user_id` references `auth.users`,
  every table has `ENABLE ROW LEVEL SECURITY`, every file has the revoke
  before the grants, every policy uses `auth.uid()`, no executable
  `GRANT ALL` to `anon` or `authenticated` (the only occurrences are in
  comments stating the prohibition), no secrets, passwords, keys, or URLs.
- SQL was not executed against any live project. Run the migrations
  against a throwaway Supabase project before applying them to the real
  Mews2 project, and run the second-user isolation test there first.
