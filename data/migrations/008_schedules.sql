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
