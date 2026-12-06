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
