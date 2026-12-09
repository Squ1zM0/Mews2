-- Mews2 migration 021: coach_notes
-- Coaching notes and reminders for the Live Voice Chat life coach
-- (ui/app/live-voice-chat.html), via POST /api/coach-notes.ts.
-- Added Dec 8, 2026. One table covers both kinds: kind 'note' is a
-- saved coaching note, kind 'reminder' is a reminder with a due time.
-- The voice page has no signed-in user: the serverless endpoint talks to
-- PostgREST with the service_role key server-side, so this table has no
-- user_id column and no per-user policies. Anon and authenticated get
-- nothing; only service_role gets explicit DML grants.
--
-- Safe pattern: revoke first, then RLS with policies, then grant only
-- what each role needs. Never GRANT ALL to anon or authenticated.
-- (Same 2026-10-30 Supabase rule as VPT: new tables get NO auto-grants.)

CREATE TABLE IF NOT EXISTS public.coach_notes (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  created_at  timestamptz NOT NULL DEFAULT now(),
  kind        text NOT NULL DEFAULT 'note'
    CHECK (kind IN ('note', 'reminder')),
  text        text NOT NULL,
  topic       text,
  due_at      timestamptz,
  done        boolean NOT NULL DEFAULT false
);

-- Recent notes/reminders first; due reminders by due time.
CREATE INDEX IF NOT EXISTS coach_notes_kind_created_idx
  ON public.coach_notes (kind, created_at DESC);
CREATE INDEX IF NOT EXISTS coach_notes_due_idx
  ON public.coach_notes (due_at)
  WHERE kind = 'reminder' AND done = false;

REVOKE ALL ON public.coach_notes FROM anon, authenticated;

ALTER TABLE public.coach_notes ENABLE ROW LEVEL SECURITY;

-- No per-user policies: the voice page is unauthenticated and the
-- endpoint uses the service_role key server-side (service_role bypasses
-- RLS). Anon/authenticated hold no grants and no policies, so the table
-- is not reachable from the browser or any client key.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_notes TO service_role;
