-- Mews2 migration 001: users
-- One row per user, created on first sign-in. The id is the Supabase Auth user id.
-- RLS: a user reads and writes only their own row. No table is readable by anon.

create table if not exists public.users (
  id uuid primary key references auth.users (id) on delete cascade,
  email text not null,
  display_name text,
  agent_name text not null default 'Cobalt',
  vibe text,
  avatar_url text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

alter table public.users enable row level security;

revoke all on table public.users from anon, authenticated;

grant select, insert, update on table public.users to authenticated;

create policy "users_select_own"
  on public.users for select to authenticated
  using (auth.uid() = id);

create policy "users_insert_own"
  on public.users for insert to authenticated
  with check (auth.uid() = id);

create policy "users_update_own"
  on public.users for update to authenticated
  using (auth.uid() = id)
  with check (auth.uid() = id);
