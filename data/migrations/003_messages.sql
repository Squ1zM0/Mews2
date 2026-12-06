-- Mews2 migration 003: messages
-- id, chat_id, role (user, assistant, system, tool), body text, attachments as JSON,
-- fingerprint text, created_at. Fingerprint is a stable content hash recorded BEFORE
-- a send, never after; never send or log the same fingerprint twice. Deleting a
-- message removes it from search at the same moment (search reads this table only).
-- Ownership is inherited from the parent chat: a message belongs to the chat owner.

create table if not exists public.messages (
  id uuid primary key default gen_random_uuid(),
  chat_id uuid not null references public.chats (id) on delete cascade,
  role text not null check (role in ('user', 'assistant', 'system', 'tool')),
  body text not null default '',
  attachments jsonb not null default '[]'::jsonb,
  fingerprint text,
  created_at timestamptz not null default now()
);

create index if not exists messages_chat_created_idx
  on public.messages (chat_id, created_at);

-- Same fingerprint twice in one chat means the same content was sent twice.
-- The dedup rule is enforced by the app before sending; the index makes
-- accidental duplicates visible and cheap to check.
create index if not exists messages_fingerprint_idx
  on public.messages (chat_id, fingerprint) where fingerprint is not null;

alter table public.messages enable row level security;

revoke all on table public.messages from anon, authenticated;

grant select, insert, update, delete on table public.messages to authenticated;

create policy "messages_select_own"
  on public.messages for select to authenticated
  using (exists (
    select 1 from public.chats c
    where c.id = messages.chat_id and c.user_id = auth.uid()
  ));

create policy "messages_insert_own"
  on public.messages for insert to authenticated
  with check (exists (
    select 1 from public.chats c
    where c.id = messages.chat_id and c.user_id = auth.uid()
  ));

create policy "messages_update_own"
  on public.messages for update to authenticated
  using (exists (
    select 1 from public.chats c
    where c.id = messages.chat_id and c.user_id = auth.uid()
  ))
  with check (exists (
    select 1 from public.chats c
    where c.id = messages.chat_id and c.user_id = auth.uid()
  ));

create policy "messages_delete_own"
  on public.messages for delete to authenticated
  using (exists (
    select 1 from public.chats c
    where c.id = messages.chat_id and c.user_id = auth.uid()
  ));
