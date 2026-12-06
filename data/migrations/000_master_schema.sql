-- Mews2 MASTER SCHEMA migration (one-time consolidation, 2026-12-06)
-- Generated from data/migrations/001 through 019, verbatim, in order.
-- Purpose: clean re-apply after dropping the foreign schema that was found
-- living in the mews2 Supabase project on 2026-12-06 (same 19 table names,
-- wrong columns, all empty). This file drops all 19 tables first, then
-- recreates them exactly as the per-table migrations define them.
-- DO NOT apply 001-019 after this file: their CREATE POLICY statements have
-- no IF NOT EXISTS and would fail on the policies this file creates.
-- The per-table files remain the canonical source; future migrations are
-- 020+. Do not hand-edit this file; regenerate it from 001-019 if needed.
-- Verified by Freddy's word Dec 6, 2026: drop all 19, one master migration,
-- drop + apply in a single run so the result is verified in one shot.

drop table if exists public.users, public.chats, public.messages, public.memory, public.people, public.goals, public.goal_entries, public.schedules, public.schedule_runs, public.approvals, public.files, public.artifacts, public.connectors, public.feed_posts, public.ideas, public.rate_limit_events, public.stop_tokens, public.credentials, public.browser_tasks cascade;

-- ============================================================ 001_users.sql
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

-- ============================================================ 002_chats.sql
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

-- ============================================================ 003_messages.sql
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

-- ============================================================ 004_memory.sql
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

-- ============================================================ 005_people.sql
-- Mews2 migration 005: people
-- Source: MASTER.xml data_model, table people.
-- One row per person or org the user actually works with.
-- Supabase rule (AGENTS.md 2026-10-30): explicit grants and RLS policies
-- in the same migration. Never GRANT ALL to anon or authenticated.

CREATE TABLE IF NOT EXISTS public.people (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  name text NOT NULL,
  relationship text,
  contact_details jsonb NOT NULL DEFAULT '{}'::jsonb,
  notes text,
  last_contact_at timestamptz,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS people_user_id_idx ON public.people (user_id);
CREATE INDEX IF NOT EXISTS people_last_contact_idx ON public.people (user_id, last_contact_at DESC NULLS LAST);

-- RLS on, owner-only.
ALTER TABLE public.people ENABLE ROW LEVEL SECURITY;

CREATE POLICY people_select_own ON public.people
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY people_insert_own ON public.people
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY people_update_own ON public.people
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY people_delete_own ON public.people
  FOR DELETE USING (auth.uid() = user_id);

-- Explicit grants only. Anon gets nothing; authenticated gets only
-- the operations the app needs, and RLS restricts them to owned rows.
REVOKE ALL ON public.people FROM anon, authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.people TO authenticated;

-- ============================================================ 006_goals.sql
-- Mews2 migration 006: goals
-- Source: MASTER.xml data_model, table goals.
-- Durable milestones. Status tracking or completed; complete instead of
-- delete (delete only on explicit user request or creation by mistake).
-- parent_goal_id gives exactly ONE level of subgoals: a goal whose parent
-- is itself a subgoal is rejected by the trigger below.
-- Supabase rule (AGENTS.md 2026-10-30): explicit grants and RLS policies
-- in the same migration. Never GRANT ALL to anon or authenticated.

CREATE TABLE IF NOT EXISTS public.goals (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  title text NOT NULL,
  description text,
  status text NOT NULL DEFAULT 'tracking'
    CHECK (status IN ('tracking', 'completed')),
  parent_goal_id uuid REFERENCES public.goals (id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  completed_at timestamptz
);

CREATE INDEX IF NOT EXISTS goals_user_id_idx ON public.goals (user_id);
CREATE INDEX IF NOT EXISTS goals_parent_idx ON public.goals (parent_goal_id);
CREATE INDEX IF NOT EXISTS goals_status_idx ON public.goals (user_id, status);

-- Exactly one level of subgoals: a parent must be a top-level goal
-- (its own parent_goal_id is NULL). A subgoal cannot have children.
CREATE OR REPLACE FUNCTION public.goals_enforce_one_level()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
  IF NEW.parent_goal_id IS NOT NULL THEN
    IF EXISTS (
      SELECT 1 FROM public.goals
      WHERE id = NEW.parent_goal_id AND parent_goal_id IS NOT NULL
    ) THEN
      RAISE EXCEPTION 'goals support exactly one level of subgoals: parent % is itself a subgoal', NEW.parent_goal_id;
    END IF;
    IF NEW.parent_goal_id = NEW.id THEN
      RAISE EXCEPTION 'a goal cannot be its own parent';
    END IF;
  END IF;
  RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS goals_one_level ON public.goals;
CREATE TRIGGER goals_one_level
  BEFORE INSERT OR UPDATE OF parent_goal_id ON public.goals
  FOR EACH ROW EXECUTE FUNCTION public.goals_enforce_one_level();

-- completed_at is set exactly when status becomes completed, cleared
-- when a completed goal is reopened to tracking.
CREATE OR REPLACE FUNCTION public.goals_sync_completed_at()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
  IF NEW.status = 'completed' AND OLD.status <> 'completed' THEN
    NEW.completed_at := now();
  ELSIF NEW.status = 'tracking' THEN
    NEW.completed_at := NULL;
  END IF;
  RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS goals_completed_at ON public.goals;
CREATE TRIGGER goals_completed_at
  BEFORE UPDATE OF status ON public.goals
  FOR EACH ROW EXECUTE FUNCTION public.goals_sync_completed_at();

-- RLS on, owner-only.
ALTER TABLE public.goals ENABLE ROW LEVEL SECURITY;

CREATE POLICY goals_select_own ON public.goals
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY goals_insert_own ON public.goals
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY goals_update_own ON public.goals
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY goals_delete_own ON public.goals
  FOR DELETE USING (auth.uid() = user_id);

-- Explicit grants only. Anon gets nothing; authenticated gets only
-- the operations the app needs, and RLS restricts them to owned rows.
REVOKE ALL ON public.goals FROM anon, authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.goals TO authenticated;

-- ============================================================ 007_goal_entries.sql
-- Mews2 migration 007: goal_entries
-- Source: MASTER.xml data_model, table goal_entries.
-- Dated progress history for a goal. Entries are fixable or deletable
-- per entry. goal_entries carries user_id like every Mews2 table, so
-- ownership is checked directly, not only through the parent goal.
-- Supabase rule (AGENTS.md 2026-10-30): explicit grants and RLS policies
-- in the same migration. Never GRANT ALL to anon or authenticated.

CREATE TABLE IF NOT EXISTS public.goal_entries (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  goal_id uuid NOT NULL REFERENCES public.goals (id) ON DELETE CASCADE,
  entry text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS goal_entries_goal_idx ON public.goal_entries (goal_id, created_at DESC);
CREATE INDEX IF NOT EXISTS goal_entries_user_id_idx ON public.goal_entries (user_id);

-- An entry must belong to the same user as its goal.
CREATE OR REPLACE FUNCTION public.goal_entries_enforce_same_owner()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
  IF NOT EXISTS (
    SELECT 1 FROM public.goals
    WHERE id = NEW.goal_id AND user_id = NEW.user_id
  ) THEN
    RAISE EXCEPTION 'goal_entries must belong to the same user as their goal';
  END IF;
  RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS goal_entries_same_owner ON public.goal_entries;
CREATE TRIGGER goal_entries_same_owner
  BEFORE INSERT OR UPDATE OF goal_id, user_id ON public.goal_entries
  FOR EACH ROW EXECUTE FUNCTION public.goal_entries_enforce_same_owner();

-- RLS on, owner-only.
ALTER TABLE public.goal_entries ENABLE ROW LEVEL SECURITY;

CREATE POLICY goal_entries_select_own ON public.goal_entries
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY goal_entries_insert_own ON public.goal_entries
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY goal_entries_update_own ON public.goal_entries
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY goal_entries_delete_own ON public.goal_entries
  FOR DELETE USING (auth.uid() = user_id);

-- Explicit grants only. Anon gets nothing; authenticated gets only
-- the operations the app needs, and RLS restricts them to owned rows.
REVOKE ALL ON public.goal_entries FROM anon, authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.goal_entries TO authenticated;

-- ============================================================ 008_schedules.sql
-- Mews2 migration 008: schedules
-- Source: MASTER.xml data_model, table schedules.
-- Stop is a first-class state: last_status 'cancelled' is distinct from
-- 'completed', and error_text carries 'stopped by user request'.
-- A paused recurring schedule resumes on re-enable at its next occurrence,
-- no backfill, no immediate fire. A runonce stopped mid-run does not resume.

CREATE TABLE IF NOT EXISTS public.schedules (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id     uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  title       text NOT NULL,
  kind        text NOT NULL CHECK (kind IN ('cron', 'hook', 'reminder')),
  schedule    text NOT NULL,
  body        text NOT NULL DEFAULT '',
  enabled     boolean NOT NULL DEFAULT true,
  next_run_at timestamptz,
  last_run_at timestamptz,
  last_status text NOT NULL DEFAULT 'pending'
    CHECK (last_status IN ('pending', 'running', 'completed', 'cancelled', 'failed')),
  error_text  text,
  created_at  timestamptz NOT NULL DEFAULT now(),
  updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS schedules_user_id_idx ON public.schedules (user_id);
CREATE INDEX IF NOT EXISTS schedules_next_run_at_idx ON public.schedules (next_run_at)
  WHERE enabled = true;

-- Safe pattern: revoke first, then RLS with policies, then grant only what
-- each role needs. Never GRANT ALL to anon or authenticated.
REVOKE ALL ON public.schedules FROM anon, authenticated;

ALTER TABLE public.schedules ENABLE ROW LEVEL SECURITY;

CREATE POLICY schedules_select_own ON public.schedules
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY schedules_insert_own ON public.schedules
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY schedules_update_own ON public.schedules
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY schedules_delete_own ON public.schedules
  FOR DELETE USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.schedules TO authenticated;
GRANT ALL ON public.schedules TO service_role;

-- ============================================================ 009_schedule_runs.sql
-- Mews2 migration 009: schedule_runs
-- Source: MASTER.xml data_model, table schedule_runs.
-- Every run is logged, so a stop can be audited after the fact.
-- user_id is denormalized from the parent schedule so the owner-only RLS
-- policy can be enforced directly on this table without a join.

CREATE TABLE IF NOT EXISTS public.schedule_runs (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  schedule_id    uuid NOT NULL REFERENCES public.schedules (id) ON DELETE CASCADE,
  user_id        uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  started_at     timestamptz NOT NULL DEFAULT now(),
  finished_at    timestamptz,
  status         text NOT NULL DEFAULT 'pending'
    CHECK (status IN ('pending', 'running', 'completed', 'cancelled', 'failed')),
  result_summary text,
  created_at     timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS schedule_runs_schedule_id_idx ON public.schedule_runs (schedule_id);
CREATE INDEX IF NOT EXISTS schedule_runs_user_id_idx ON public.schedule_runs (user_id);

REVOKE ALL ON public.schedule_runs FROM anon, authenticated;

ALTER TABLE public.schedule_runs ENABLE ROW LEVEL SECURITY;

CREATE POLICY schedule_runs_select_own ON public.schedule_runs
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY schedule_runs_insert_own ON public.schedule_runs
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY schedule_runs_update_own ON public.schedule_runs
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY schedule_runs_delete_own ON public.schedule_runs
  FOR DELETE USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.schedule_runs TO authenticated;
GRANT ALL ON public.schedule_runs TO service_role;

-- ============================================================ 010_approvals.sql
-- Mews2 migration 010: approvals
-- Source: MASTER.xml data_model, table approvals.
-- Timed out is a real terminal state, not a denial. A pending approval
-- blocks the action it gates and nothing else.
-- Voice authorization fields (decision d15, Phase 2 calls): record shape
-- settled in Phase 1. All nullable; ordinary approvals carry no voice
-- fields. voice_snippet_url is a Supabase Storage reference to the short
-- consent snippet recorded at the authorization moment only; no other call
-- audio is recorded. grant_scope is one_time or standing, per the user's
-- words at grant time. scope_text says what the grant covers; granted_for
-- names the specific instance and call; revoked_at marks a revoked
-- standing grant (revocation takes effect immediately).

CREATE TABLE IF NOT EXISTS public.approvals (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id     uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  action      text NOT NULL,
  target      text NOT NULL,
  status      text NOT NULL DEFAULT 'pending'
    CHECK (status IN ('pending', 'approved', 'denied', 'timed_out')),
  decided_at  timestamptz,
  decided_by  text,
  expires_at  timestamptz,
  voice_snippet_url text,
  grant_scope     text CHECK (grant_scope IN ('one_time', 'standing')),
  scope_text      text,
  granted_for     text,
  revoked_at      timestamptz,
  created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS approvals_user_id_idx ON public.approvals (user_id);
CREATE INDEX IF NOT EXISTS approvals_status_idx ON public.approvals (status)
  WHERE status = 'pending';
CREATE INDEX IF NOT EXISTS approvals_standing_idx ON public.approvals (user_id)
  WHERE grant_scope = 'standing' AND revoked_at IS NULL;

REVOKE ALL ON public.approvals FROM anon, authenticated;

ALTER TABLE public.approvals ENABLE ROW LEVEL SECURITY;

CREATE POLICY approvals_select_own ON public.approvals
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY approvals_insert_own ON public.approvals
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY approvals_update_own ON public.approvals
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY approvals_delete_own ON public.approvals
  FOR DELETE USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.approvals TO authenticated;
GRANT ALL ON public.approvals TO service_role;

-- ============================================================ 011_files.sql
-- Mews2 migration 011: files
-- MASTER.xml data_model: files
-- Workspace files live in Supabase Storage; this table is the metadata index.
-- Trashed files are recoverable about 30 days, then hard deleted.

CREATE TABLE IF NOT EXISTS public.files (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    rel_path    text NOT NULL,
    kind        text NOT NULL CHECK (kind IN ('chat upload', 'generated', 'artifact', 'space')),
    size        bigint NOT NULL DEFAULT 0 CHECK (size >= 0),
    mime        text NOT NULL DEFAULT 'application/octet-stream',
    created_at  timestamptz NOT NULL DEFAULT now(),
    trashed_at  timestamptz NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS files_user_path_idx
    ON public.files (user_id, rel_path)
    WHERE trashed_at IS NULL;

CREATE INDEX IF NOT EXISTS files_user_created_idx
    ON public.files (user_id, created_at DESC);

CREATE INDEX IF NOT EXISTS files_trashed_idx
    ON public.files (trashed_at)
    WHERE trashed_at IS NOT NULL;

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.files FROM anon, authenticated;

ALTER TABLE public.files ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY files_select_own ON public.files
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY files_insert_own ON public.files
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY files_update_own ON public.files
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY files_delete_own ON public.files
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.files TO authenticated;

-- ============================================================ 012_artifacts.sql
-- Mews2 migration 012: artifacts
-- MASTER.xml data_model: artifacts
-- Sharing makes a public link; unsharing revokes it. Visitors see the version
-- last shared; edits reach visitors only on re-share. Only the newest 10
-- versions are kept (enforced in the API layer, see api_surface).

CREATE TABLE IF NOT EXISTS public.artifacts (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    slug        text NOT NULL,
    name        text NOT NULL,
    kind        text NOT NULL CHECK (kind IN ('document', 'pdf', 'deck', 'sheet', 'web_static', 'web_fullstack')),
    share_url   text NULL,
    shared      boolean NOT NULL DEFAULT false,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS artifacts_user_slug_idx
    ON public.artifacts (user_id, slug);

CREATE INDEX IF NOT EXISTS artifacts_user_updated_idx
    ON public.artifacts (user_id, updated_at DESC);

CREATE INDEX IF NOT EXISTS artifacts_shared_idx
    ON public.artifacts (shared)
    WHERE shared = true;

-- Keep updated_at current on every edit.
CREATE OR REPLACE FUNCTION public.artifacts_touch_updated_at()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS artifacts_touch_updated_at ON public.artifacts;
CREATE TRIGGER artifacts_touch_updated_at
    BEFORE UPDATE ON public.artifacts
    FOR EACH ROW EXECUTE FUNCTION public.artifacts_touch_updated_at();

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.artifacts FROM anon, authenticated;

ALTER TABLE public.artifacts ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY artifacts_select_own ON public.artifacts
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY artifacts_insert_own ON public.artifacts
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY artifacts_update_own ON public.artifacts
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY artifacts_delete_own ON public.artifacts
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.artifacts TO authenticated;

-- ============================================================ 013_connectors.sql
-- Mews2 migration 013: connectors
-- MASTER.xml data_model: connectors
-- View means connected, Connect means not connected, matching the live Muse list.
-- OAuth tokens and credentials are never stored here; this table is status only.

CREATE TABLE IF NOT EXISTS public.connectors (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id      uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    provider     text NOT NULL,
    status       text NOT NULL DEFAULT 'not_connected' CHECK (status IN ('connected', 'not_connected')),
    scopes       jsonb NOT NULL DEFAULT '[]'::jsonb,
    connected_at timestamptz NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS connectors_user_provider_idx
    ON public.connectors (user_id, provider);

CREATE INDEX IF NOT EXISTS connectors_user_status_idx
    ON public.connectors (user_id, status);

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.connectors FROM anon, authenticated;

ALTER TABLE public.connectors ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY connectors_select_own ON public.connectors
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY connectors_insert_own ON public.connectors
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY connectors_update_own ON public.connectors
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY connectors_delete_own ON public.connectors
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.connectors TO authenticated;

-- ============================================================ 014_feed_posts.sql
-- Mews2 migration 014: feed_posts
-- MASTER.xml data_model: feed_posts
-- Posts are authored fresh under the current brief; a brief edit starts a fresh
-- post, published posts never rewrite. Delete is permanent, there is no trash
-- for feed units.

CREATE TABLE IF NOT EXISTS public.feed_posts (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id       uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    title         text NOT NULL,
    body          text NOT NULL DEFAULT '',
    brief_version int NOT NULL DEFAULT 1 CHECK (brief_version >= 1),
    status        text NOT NULL DEFAULT 'published' CHECK (status IN ('published', 'deleted')),
    created_at    timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS feed_posts_user_created_idx
    ON public.feed_posts (user_id, created_at DESC);

CREATE INDEX IF NOT EXISTS feed_posts_user_status_idx
    ON public.feed_posts (user_id, status);

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.feed_posts FROM anon, authenticated;

ALTER TABLE public.feed_posts ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY feed_posts_select_own ON public.feed_posts
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY feed_posts_insert_own ON public.feed_posts
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY feed_posts_update_own ON public.feed_posts
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY feed_posts_delete_own ON public.feed_posts
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.feed_posts TO authenticated;

-- ============================================================ 015_ideas.sql
-- Mews2 migration 015: ideas
-- MASTER.xml data_model: ideas
-- Cards retire after about two weeks past the newest refresh or when done,
-- cancelled, or no longer applies.

CREATE TABLE IF NOT EXISTS public.ideas (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    title      text NOT NULL,
    body       text NOT NULL DEFAULT '',
    status     text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'built', 'retired', 'dismissed')),
    created_at timestamptz NOT NULL DEFAULT now(),
    retired_at timestamptz NULL
);

CREATE INDEX IF NOT EXISTS ideas_user_created_idx
    ON public.ideas (user_id, created_at DESC);

CREATE INDEX IF NOT EXISTS ideas_user_status_idx
    ON public.ideas (user_id, status);

CREATE INDEX IF NOT EXISTS ideas_retired_idx
    ON public.ideas (retired_at)
    WHERE retired_at IS NOT NULL;

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.ideas FROM anon, authenticated;

ALTER TABLE public.ideas ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY ideas_select_own ON public.ideas
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY ideas_insert_own ON public.ideas
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY ideas_update_own ON public.ideas
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY ideas_delete_own ON public.ideas
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.ideas TO authenticated;

-- ============================================================ 016_rate_limit_events.sql
-- Mews2 migration 016: rate_limit_events
-- Source: MASTER.xml data_model (folded in Dec 5, 2026, integration I2)
-- and the chat API's sql/required_tables.sql, which defined this table
-- before the data model knew about it.
-- One row per dispatched LLM request. The limiter counts rows in the
-- last 60 seconds; 40 rows means the window is full. The canonical
-- in-memory limiter (mews2_limiter) cannot be the store in a stateless
-- Vercel Function, so this table is the store and the chat crate's
-- limiter module is the adapter that applies the canonical budgets
-- and outcomes to it.

CREATE TABLE IF NOT EXISTS public.rate_limit_events (
  id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS rate_limit_events_user_created_idx
  ON public.rate_limit_events (user_id, created_at DESC);

-- Safe pattern: revoke first, then RLS with policies, then grant only what
-- each role needs. Never GRANT ALL to anon or authenticated.
REVOKE ALL ON public.rate_limit_events FROM anon, authenticated;

ALTER TABLE public.rate_limit_events ENABLE ROW LEVEL SECURITY;

CREATE POLICY rate_limit_events_select_own ON public.rate_limit_events
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY rate_limit_events_insert_own ON public.rate_limit_events
  FOR INSERT WITH CHECK (auth.uid() = user_id);

GRANT SELECT, INSERT ON public.rate_limit_events TO authenticated;
GRANT ALL ON public.rate_limit_events TO service_role;

-- Old events are noise after their window passes. Prune anything older
-- than one hour; the limiter only ever looks back 60 seconds.
-- Run as a scheduled cleanup, not from the API.

-- ============================================================ 017_stop_tokens.sql
-- Mews2 migration 017: stop_tokens
-- Source: MASTER.xml data_model and stop_token_design (folded in
-- Dec 5, 2026, integration I2) and the chat API's
-- sql/required_tables.sql, which defined this table before the data
-- model knew about it.
-- One row per unit of work that can be stopped. Cancelled is set true
-- by the stop call. Cancelled is a distinct terminal state from
-- completed. The row round-trips into the canonical stop token
-- (mews2_stop) via its snapshot: scope maps to the token kind,
-- scope_id is the work id.
-- The stopped_by, stopped_at, and reason columns are an extension
-- over the original definition in required_tables.sql: MASTER's
-- stop_token_design requires a stop to record who stopped it, when,
-- and why ("stopped by user request"). They are nullable because a
-- token row is created un-cancelled, before any stop exists.

CREATE TABLE IF NOT EXISTS public.stop_tokens (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id     uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  scope       text NOT NULL,
  scope_id    text NOT NULL,
  cancelled   boolean NOT NULL DEFAULT false,
  stopped_by  text,
  stopped_at  timestamptz,
  reason      text,
  created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS stop_tokens_scope_idx
  ON public.stop_tokens (scope, scope_id) WHERE cancelled IS TRUE;

-- Safe pattern: revoke first, then RLS with policies, then grant only what
-- each role needs. Never GRANT ALL to anon or authenticated.
REVOKE ALL ON public.stop_tokens FROM anon, authenticated;

ALTER TABLE public.stop_tokens ENABLE ROW LEVEL SECURITY;

CREATE POLICY stop_tokens_select_own ON public.stop_tokens
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY stop_tokens_insert_own ON public.stop_tokens
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY stop_tokens_update_own ON public.stop_tokens
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE ON public.stop_tokens TO authenticated;
GRANT ALL ON public.stop_tokens TO service_role;

-- ============================================================ 018_credentials.sql
-- Mews2 migration 018: credentials
-- Source: MASTER.xml data_model, table credentials (line 114), decision
-- d21 (line 475), and the secure_storage section (lines 194-202).
-- Added Dec 6, 2026 by d21, taking the model to 18 tables.
-- The Secure Vault. One row per stored key or login secret. Values are
-- encrypted at rest and never leave the server side; list and read calls
-- return metadata only, never a value.
-- encrypted_value is opaque server-side ciphertext (text holding the
-- encrypted blob). No database-level crypto is defined here: MASTER.xml
-- says only "encrypted at rest" and never names a mechanism, so the
-- column stores whatever the server-side capture flow encrypted. See
-- the gap doc for the open type question (text vs bytea).
-- Status values are exactly the four in the model. The secure_storage
-- rules mention marking a failed verification "failed", but "failed" is
-- NOT one of the four model values, so it is deliberately not in the
-- CHECK below; that wording gap is flagged in the gap doc for a ruling.
-- The daily maintenance job deletes deprecated keys server-side, so
-- service_role gets the same explicit DML privileges as authenticated.
-- Names are unique per service (secure_storage, "Names are unique per
-- service so a list never shows two identical rows"), scoped per user.

CREATE TABLE IF NOT EXISTS public.credentials (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id         uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  service         text NOT NULL,
  custom_name     text NOT NULL,
  purpose         text NOT NULL,
  encrypted_value text NOT NULL,
  status          text NOT NULL DEFAULT 'active'
    CHECK (status IN ('active', 'expired', 'revoked', 'superseded')),
  created_at      timestamptz NOT NULL DEFAULT now(),
  last_used_at    timestamptz,
  expires_at      timestamptz
);

-- Names are unique per service, scoped per user. This index also serves
-- plain per-user lookups (user_id is leftmost), so no separate
-- user_id-only index is needed.
CREATE UNIQUE INDEX IF NOT EXISTS credentials_user_service_name_idx
  ON public.credentials (user_id, service, custom_name);

-- The daily maintenance job looks for deprecated keys by status; the
-- partial index keeps that scan cheap.
CREATE INDEX IF NOT EXISTS credentials_deprecated_idx
  ON public.credentials (user_id)
  WHERE status IN ('expired', 'revoked', 'superseded');

-- Safe pattern: revoke first, then RLS with policies, then grant only what
-- each role needs. Never GRANT ALL to anon or authenticated.
REVOKE ALL ON public.credentials FROM anon, authenticated;

ALTER TABLE public.credentials ENABLE ROW LEVEL SECURITY;

CREATE POLICY credentials_select_own ON public.credentials
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY credentials_insert_own ON public.credentials
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY credentials_update_own ON public.credentials
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY credentials_delete_own ON public.credentials
  FOR DELETE USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.credentials TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.credentials TO service_role;

-- ============================================================ 019_browser_tasks.sql
-- Mews2 migration 019: browser_tasks
-- Source: MASTER.xml browser_mode, "Data model" item (line 333), and
-- decision d22 (line 476) for the user-control model. Phase 2 per d5.
-- One row per live-browser task. One stop token per task (stop_tokens,
-- migration 017); closing the window stops the task, and stopping the
-- task cancels the window. The owning chat is notified on stop.
-- The browser host owns live browser state; Supabase owns this durable
-- record. There is NO takeover route or column (d22): the user's touch
-- is the takeover, and pause/resume is host-side state, not stored here.
-- The start route takes (site, assignment, chat_id), but the model
-- defines NO column for the assignment: it is the chat's content and
-- the instruction passed to the host, not a stored field. No assignment
-- column is added here; see the gap doc.
-- The model lists no updated_at for this table (unlike chats and
-- stop_tokens), so none is added: status changes are tracked by status
-- and closed_at only.
-- Nullability is under-specified in the model line (no field is marked
-- nullable, yet an open task plainly has no closed_at). The nullable
-- choices below are the conservative readings, each flagged in the gap
-- doc: closed_at, current_url, window_id, profile, and stop_token_id
-- are nullable; id, user_id, chat_id, site, status, and created_at are
-- NOT NULL.

CREATE TABLE IF NOT EXISTS public.browser_tasks (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id       uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  chat_id       uuid NOT NULL REFERENCES public.chats (id) ON DELETE CASCADE,
  stop_token_id uuid REFERENCES public.stop_tokens (id) ON DELETE SET NULL,
  status        text NOT NULL DEFAULT 'active'
    CHECK (status IN ('active', 'building', 'closed', 'cancelled', 'error')),
  site          text NOT NULL,
  current_url   text,
  window_id     text,
  profile       text,
  created_at    timestamptz NOT NULL DEFAULT now(),
  closed_at     timestamptz
);

CREATE INDEX IF NOT EXISTS browser_tasks_user_created_idx
  ON public.browser_tasks (user_id, created_at DESC);

CREATE INDEX IF NOT EXISTS browser_tasks_chat_id_idx
  ON public.browser_tasks (chat_id);

-- One stop token per browser task. Partial unique index because
-- stop_token_id is nullable (the token may be created after the row).
CREATE UNIQUE INDEX IF NOT EXISTS browser_tasks_stop_token_idx
  ON public.browser_tasks (stop_token_id)
  WHERE stop_token_id IS NOT NULL;

-- Safe pattern: revoke first, then RLS with policies, then grant only what
-- each role needs. Never GRANT ALL to anon or authenticated.
REVOKE ALL ON public.browser_tasks FROM anon, authenticated;

ALTER TABLE public.browser_tasks ENABLE ROW LEVEL SECURITY;

CREATE POLICY browser_tasks_select_own ON public.browser_tasks
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY browser_tasks_insert_own ON public.browser_tasks
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY browser_tasks_update_own ON public.browser_tasks
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY browser_tasks_delete_own ON public.browser_tasks
  FOR DELETE USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.browser_tasks TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.browser_tasks TO service_role;

