-- Mews2 migration 023: per-person auth scoping for coach tables
-- Email + Passkey sign-in (Freddy, Dec 9, 2026): one profile and one
-- memory per person. The coach tables that exist today get a user_id
-- so every row belongs to exactly one Supabase Auth user.
--
-- SCOPE — only the coach tables that exist:
--   public.coach_notes (021) and public.debug_logs (022).
-- coach_profile / coach_sessions / coach_turns / coach_facts do NOT
-- exist yet — the memory system is research/design only, not built.
-- When those tables are created, they get user_id NOT NULL from
-- birth (see the auth design in the Memory retention research chat);
-- this migration must not be read as creating them.
--
-- user_id is NULLABLE here on purpose: existing anonymous coach_notes
-- rows (and debug snapshots) predate auth and have no user yet. At
-- cutover, the anonymous coach_notes rows are attributed to Freddy's
-- auth id once his first sign-in creates it; a follow-up migration
-- then sets the column NOT NULL. Do not backfill with a fake id and
-- do not delete the anonymous rows.
--
-- RLS moves from service-role-only to per-user scoping, following
-- migration 004's pattern: anon gets nothing; authenticated gets
-- owner-only policies (auth.uid() = user_id); service_role keeps its
-- grants and bypasses RLS, so the Vercel endpoints remain the
-- enforcement point — they verify the caller's JWT and set user_id
-- from the verified token, never from anything the client sends.
--
-- Safe pattern: revoke first, then RLS with policies, then grant only
-- what each role needs. Never GRANT ALL to anon or authenticated.
-- (Same 2026-10-30 Supabase rule as VPT: new tables get NO auto-grants.)

-- ---------------------------------------------------------------- coach_notes
ALTER TABLE public.coach_notes
  ADD COLUMN IF NOT EXISTS user_id uuid REFERENCES auth.users (id) ON DELETE CASCADE;

CREATE INDEX IF NOT EXISTS coach_notes_user_created_idx
  ON public.coach_notes (user_id, created_at DESC);

REVOKE ALL ON public.coach_notes FROM anon, authenticated;

ALTER TABLE public.coach_notes ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "coach_notes_select_own" ON public.coach_notes;
CREATE POLICY "coach_notes_select_own"
  ON public.coach_notes FOR SELECT TO authenticated
  USING (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_notes_insert_own" ON public.coach_notes;
CREATE POLICY "coach_notes_insert_own"
  ON public.coach_notes FOR INSERT TO authenticated
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_notes_update_own" ON public.coach_notes;
CREATE POLICY "coach_notes_update_own"
  ON public.coach_notes FOR UPDATE TO authenticated
  USING (auth.uid() = user_id)
  WITH CHECK (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE ON public.coach_notes TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_notes TO service_role;

-- ---------------------------------------------------------------- debug_logs
ALTER TABLE public.debug_logs
  ADD COLUMN IF NOT EXISTS user_id uuid REFERENCES auth.users (id) ON DELETE CASCADE;

CREATE INDEX IF NOT EXISTS debug_logs_user_created_idx
  ON public.debug_logs (user_id, created_at DESC);

REVOKE ALL ON public.debug_logs FROM anon, authenticated;

ALTER TABLE public.debug_logs ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "debug_logs_select_own" ON public.debug_logs;
CREATE POLICY "debug_logs_select_own"
  ON public.debug_logs FOR SELECT TO authenticated
  USING (auth.uid() = user_id);

DROP POLICY IF EXISTS "debug_logs_insert_own" ON public.debug_logs;
CREATE POLICY "debug_logs_insert_own"
  ON public.debug_logs FOR INSERT TO authenticated
  WITH CHECK (auth.uid() = user_id);

GRANT SELECT, INSERT ON public.debug_logs TO authenticated;
GRANT SELECT, INSERT, DELETE ON public.debug_logs TO service_role;
