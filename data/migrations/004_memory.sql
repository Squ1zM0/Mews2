-- Mews2 migration 004: memory
-- id, user_id, fact text, kind (fact, preference, decision, relationship,
-- commitment), source, confidence, created_at, updated_at, superseded_by nullable.
-- Memory is durable and curated, not a transcript. A correction supersedes the old
-- claim and keeps the history; it does not silently rewrite it.

create table if not exists public.memory (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users (id) on delete cascade,
  fact text not null,
  kind text not null check (kind in ('fact', 'preference', 'decision', 'relationship', 'commitment')),
  source text,
  confidence numeric(3, 2) not null default 1.00 check (confidence >= 0 and confidence <= 1),
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  superseded_by uuid references public.memory (id) on delete set null
);

create index if not exists memory_user_kind_idx
  on public.memory (user_id, kind, created_at desc);

create index if not exists memory_superseded_idx
  on public.memory (superseded_by) where superseded_by is not null;

alter table public.memory enable row level security;

revoke all on table public.memory from anon, authenticated;

grant select, insert, update, delete on table public.memory to authenticated;

create policy "memory_select_own"
  on public.memory for select to authenticated
  using (auth.uid() = user_id);

create policy "memory_insert_own"
  on public.memory for insert to authenticated
  with check (auth.uid() = user_id);

create policy "memory_update_own"
  on public.memory for update to authenticated
  using (auth.uid() = user_id)
  with check (auth.uid() = user_id);

create policy "memory_delete_own"
  on public.memory for delete to authenticated
  using (auth.uid() = user_id);
