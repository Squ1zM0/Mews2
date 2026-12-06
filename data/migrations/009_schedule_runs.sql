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
