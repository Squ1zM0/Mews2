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
