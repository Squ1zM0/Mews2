-- Mews2 migration 002: chats
-- id, user_id, title, kind (main or side), archived, pinned, created_at, updated_at,
-- last_message_at. Main chat is one row per user and cannot be archived or deleted.
-- Archive is hide, not delete: archived rows stay, hidden from the default list.
-- Delete is a hard delete of the chat and its messages, irreversible.

create table if not exists public.chats (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users (id) on delete cascade,
  title text not null,
  kind text not null check (kind in ('main', 'side')),
  archived boolean not null default false,
  pinned boolean not null default false,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  last_message_at timestamptz
);

-- Exactly one main chat per user.
create unique index if not exists chats_one_main_per_user
  on public.chats (user_id) where kind = 'main';

create index if not exists chats_user_updated_idx
  on public.chats (user_id, updated_at desc);

alter table public.chats enable row level security;

revoke all on table public.chats from anon, authenticated;

grant select, insert, update, delete on table public.chats to authenticated;

create policy "chats_select_own"
  on public.chats for select to authenticated
  using (auth.uid() = user_id);

create policy "chats_insert_own"
  on public.chats for insert to authenticated
  with check (auth.uid() = user_id);

create policy "chats_update_own"
  on public.chats for update to authenticated
  using (auth.uid() = user_id)
  with check (auth.uid() = user_id);

create policy "chats_delete_own"
  on public.chats for delete to authenticated
  using (auth.uid() = user_id);

-- Main chat protection: it can never be archived and never be deleted.
-- Enforced in the database, not only in the app, so no API bug can break it.
create or replace function public.prevent_main_chat_archive_or_delete()
returns trigger
language plpgsql
as $$
begin
  if old.kind = 'main' then
    if tg_op = 'DELETE' then
      raise exception 'main chat cannot be deleted';
    end if;
    if tg_op = 'UPDATE' and new.archived is true then
      raise exception 'main chat cannot be archived';
    end if;
  end if;
  return new;
end;
$$;

drop trigger if exists chats_protect_main on public.chats;

create trigger chats_protect_main
  before update of archived or delete on public.chats
  for each row execute function public.prevent_main_chat_archive_or_delete();
