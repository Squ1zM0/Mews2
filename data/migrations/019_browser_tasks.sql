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
