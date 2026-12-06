-- Mews2 chat API: tables the routes need that are NOT in the 15-table
-- data model in MASTER.xml. The S2 data agent should fold these into the
-- migrations. Until then, the limiter and stop-token modules fail with an
-- upstream error instead of silently running without a limit or a stop.
-- Same grant rule as every other migration: revoke all from
-- anon/authenticated first, enable RLS, grant only what each role needs.

-- One row per dispatched LLM request. The limiter counts rows in the last
-- 60 seconds; 40 rows means the window is full.
create table if not exists public.rate_limit_events (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users (id) on delete cascade,
  created_at timestamptz not null default now()
);

create index if not exists rate_limit_events_user_created_idx
  on public.rate_limit_events (user_id, created_at desc);

alter table public.rate_limit_events enable row level security;

revoke all on table public.rate_limit_events from anon, authenticated;

grant select, insert on table public.rate_limit_events to authenticated;

create policy "rate_limit_events_select_own"
  on public.rate_limit_events for select to authenticated
  using (auth.uid() = user_id);

create policy "rate_limit_events_insert_own"
  on public.rate_limit_events for insert to authenticated
  with check (auth.uid() = user_id);

-- Old events are noise after their window passes. Prune anything older
-- than one hour; the limiter only ever looks back 60 seconds.
-- Run as a scheduled cleanup, not from the API.

-- One row per unit of work that can be stopped. Cancelled is set true by
-- the stop call. Cancelled is a distinct terminal state from completed.
create table if not exists public.stop_tokens (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users (id) on delete cascade,
  scope text not null,
  scope_id text not null,
  cancelled boolean not null default false,
  created_at timestamptz not null default now()
);

create index if not exists stop_tokens_scope_idx
  on public.stop_tokens (scope, scope_id) where cancelled is true;

alter table public.stop_tokens enable row level security;

revoke all on table public.stop_tokens from anon, authenticated;

grant select, insert, update on table public.stop_tokens to authenticated;

create policy "stop_tokens_select_own"
  on public.stop_tokens for select to authenticated
  using (auth.uid() = user_id);

create policy "stop_tokens_insert_own"
  on public.stop_tokens for insert to authenticated
  with check (auth.uid() = user_id);

create policy "stop_tokens_update_own"
  on public.stop_tokens for update to authenticated
  using (auth.uid() = user_id)
  with check (auth.uid() = user_id);
