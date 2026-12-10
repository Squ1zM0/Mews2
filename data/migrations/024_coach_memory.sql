-- Mews2 migration 024: coach memory — one profile and one memory per person
-- (Dec 9, 2026, Freddy: the memory half behind the sign-in front door).
--
-- The auth half already landed (migration 023: user_id + per-user RLS on
-- coach_notes/debug_logs; Passkeys on; sign-in gate live on coach-reply).
-- This migration creates the memory tables that 023 explicitly said did
-- NOT exist yet: coach_profile, coach_facts, coach_sessions, coach_turns,
-- plus the SHARED ten-books reference data (coach_books, coach_concepts).
--
-- One store for profile and persistent chat memory — NOT a separate
-- store. coach_notes stays its own table (coach_profile.current_practice
-- points at it); debug_logs stays separate. Verbatim turns are stored,
-- never loaded wholesale into the prompt: the model reads the ~400-600
-- word resume block (profile summary + last session summary + open
-- practice + due reminders) and the last 10 turns of history, same as
-- the live page already sends.
--
-- Supersede-not-overwrite (migration 004's pattern): a corrected fact
-- sets superseded_by on the old row and inserts a new row; history is
-- kept, never silently rewritten. The session-end summarizer flags a
-- contradiction and supersedes; it never overwrites in place.
--
-- No embeddings / pgvector yet — retrieval is Postgres full-text search
-- (generated tsvector + GIN) through the lookup_concepts() function.
-- Revisit embeddings only if telemetry shows paraphrase misses in
-- retrieval, or stored facts pass ~1,000.
--
-- Safe pattern: REVOKE ALL from anon/authenticated FIRST, then ENABLE
-- RLS with policies, then grant only what each role needs. NEVER GRANT
-- ALL to anon or authenticated. (Same 2026-10-30 Supabase rule as VPT:
-- new tables get NO auto-grants — a table created after that date
-- without explicit GRANTs returns 42501 through the Data API even as
-- service_role, so the grants below are part of this file, not a
-- follow-up.) Service_role keeps its grants but bypasses RLS, so the
-- Vercel endpoints are the enforcement point: they verify the caller's
-- JWT and set user_id from the verified token, never from client input.
--
-- Apply order (single combined push with the roll-up — see MERGE-PLAN.md):
--   psql "$DATABASE_URL" -f data/migrations/024_coach_memory.sql
--   psql "$DATABASE_URL" -f data/seed/024_coach_concepts_seed.sql
-- The seed file is separate because the 161 cards are generated data
-- (scripts/extract_concepts.py); this migration only creates the tables
-- and the lookup function. Rerunning this file is safe (IF NOT EXISTS /
-- DROP POLICY IF EXISTS throughout).
--
-- $0 only: Supabase free tier, Vercel Hobby, NVIDIA trial. No new service.

-- ================================================================ coach_profile
-- One row per person, enforced by the schema (user_id IS the primary key).
-- summary: 300-500 word living summary the model reads on resume.
-- facts: denormalized cache of the ACTIVE coach_facts rows (the table is
--   the audit trail; this JSONB is what the resume block reads).
-- open_loops: JSON array of {text, opened_at, session_id} — things left
--   open at a session end that the next session should pick up.
-- current_practice: JSON object {note_id, text, assigned_at, due_at}
--   pointing at the coach_notes row that carries the live practice.
-- version: optimistic-concurrency counter, +1 on every profile write.
CREATE TABLE IF NOT EXISTS public.coach_profile (
  user_id         uuid PRIMARY KEY REFERENCES auth.users (id) ON DELETE CASCADE,
  summary         text,
  facts           jsonb NOT NULL DEFAULT '{}'::jsonb,
  open_loops      jsonb NOT NULL DEFAULT '[]'::jsonb,
  current_practice jsonb NOT NULL DEFAULT '{}'::jsonb,
  version         int NOT NULL DEFAULT 1 CHECK (version >= 1),
  created_at      timestamptz NOT NULL DEFAULT now(),
  updated_at      timestamptz NOT NULL DEFAULT now()
);

REVOKE ALL ON public.coach_profile FROM anon, authenticated;

ALTER TABLE public.coach_profile ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "coach_profile_select_own" ON public.coach_profile;
CREATE POLICY "coach_profile_select_own"
  ON public.coach_profile FOR SELECT TO authenticated
  USING (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_profile_insert_own" ON public.coach_profile;
CREATE POLICY "coach_profile_insert_own"
  ON public.coach_profile FOR INSERT TO authenticated
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_profile_update_own" ON public.coach_profile;
CREATE POLICY "coach_profile_update_own"
  ON public.coach_profile FOR UPDATE TO authenticated
  USING (auth.uid() = user_id)
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_profile_delete_own" ON public.coach_profile;
CREATE POLICY "coach_profile_delete_own"
  ON public.coach_profile FOR DELETE TO authenticated
  USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_profile TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_profile TO service_role;

-- ================================================================= coach_facts
-- One durable claim per row. kind follows migration 004's set.
-- confidence 0-1. source: 'session:<uuid>' | 'resume-backfill' | 'user-stated'.
-- superseded_by: the row that replaced this one (NULL while active).
-- A correction NEVER updates fact in place — it inserts the new row and
-- sets superseded_by on the old one, so the audit trail survives.
CREATE TABLE IF NOT EXISTS public.coach_facts (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id       uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  kind          text NOT NULL CHECK (kind IN ('fact', 'preference', 'decision', 'relationship', 'commitment')),
  fact          text NOT NULL,
  confidence    numeric(3, 2) NOT NULL DEFAULT 1.00 CHECK (confidence >= 0 AND confidence <= 1),
  source        text,
  superseded_by uuid REFERENCES public.coach_facts (id) ON DELETE SET NULL,
  created_at    timestamptz NOT NULL DEFAULT now(),
  updated_at    timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS coach_facts_user_kind_idx
  ON public.coach_facts (user_id, kind, created_at DESC);
CREATE INDEX IF NOT EXISTS coach_facts_active_idx
  ON public.coach_facts (user_id, created_at DESC)
  WHERE superseded_by IS NULL;
CREATE INDEX IF NOT EXISTS coach_facts_superseded_idx
  ON public.coach_facts (superseded_by) WHERE superseded_by IS NOT NULL;

REVOKE ALL ON public.coach_facts FROM anon, authenticated;

ALTER TABLE public.coach_facts ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "coach_facts_select_own" ON public.coach_facts;
CREATE POLICY "coach_facts_select_own"
  ON public.coach_facts FOR SELECT TO authenticated
  USING (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_facts_insert_own" ON public.coach_facts;
CREATE POLICY "coach_facts_insert_own"
  ON public.coach_facts FOR INSERT TO authenticated
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_facts_update_own" ON public.coach_facts;
CREATE POLICY "coach_facts_update_own"
  ON public.coach_facts FOR UPDATE TO authenticated
  USING (auth.uid() = user_id)
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_facts_delete_own" ON public.coach_facts;
CREATE POLICY "coach_facts_delete_own"
  ON public.coach_facts FOR DELETE TO authenticated
  USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_facts TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_facts TO service_role;

-- =============================================================== coach_sessions
-- One row per coaching conversation. status open while the page is live
-- (or the tab died mid-session); closed once the session-end summary
-- lands. practice_done is tri-state on purpose: NULL = not yet reviewed
-- at the next session, true/false = reviewed and kept/dropped.
-- used_concepts: slugs of the concept cards retrieved in this session
-- (lookup_concept runs at most once per session — the array is the guard).
CREATE TABLE IF NOT EXISTS public.coach_sessions (
  id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id          uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  status           text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
  summary          text,
  highlights       jsonb NOT NULL DEFAULT '[]'::jsonb,
  practice_assigned text,
  practice_done    boolean,
  used_concepts    text[] NOT NULL DEFAULT '{}'::text[],
  started_at       timestamptz NOT NULL DEFAULT now(),
  ended_at         timestamptz,
  created_at       timestamptz NOT NULL DEFAULT now(),
  updated_at       timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS coach_sessions_user_started_idx
  ON public.coach_sessions (user_id, started_at DESC);
CREATE INDEX IF NOT EXISTS coach_sessions_open_idx
  ON public.coach_sessions (user_id, started_at DESC)
  WHERE status = 'open';

REVOKE ALL ON public.coach_sessions FROM anon, authenticated;

ALTER TABLE public.coach_sessions ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "coach_sessions_select_own" ON public.coach_sessions;
CREATE POLICY "coach_sessions_select_own"
  ON public.coach_sessions FOR SELECT TO authenticated
  USING (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_sessions_insert_own" ON public.coach_sessions;
CREATE POLICY "coach_sessions_insert_own"
  ON public.coach_sessions FOR INSERT TO authenticated
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_sessions_update_own" ON public.coach_sessions;
CREATE POLICY "coach_sessions_update_own"
  ON public.coach_sessions FOR UPDATE TO authenticated
  USING (auth.uid() = user_id)
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_sessions_delete_own" ON public.coach_sessions;
CREATE POLICY "coach_sessions_delete_own"
  ON public.coach_sessions FOR DELETE TO authenticated
  USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_sessions TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_sessions TO service_role;

-- ================================================================== coach_turns
-- Verbatim transcript, one row per spoken/typed turn. user_id is
-- denormalized on the turn so a turn is attributable without joining the
-- session (and so a turn can never leak across users if a session id is
-- ever mixed up — every read filters user_id too).
-- UNIQUE (session_id, seq, role) is the idempotency key: a retried POST
-- (page retry, coach-reply retry, beacon double-fire) is a no-op.
-- role 'tool' covers tool-result turns the page posts back.
CREATE TABLE IF NOT EXISTS public.coach_turns (
  id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  session_id uuid NOT NULL REFERENCES public.coach_sessions (id) ON DELETE CASCADE,
  user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  seq        int NOT NULL CHECK (seq >= 0),
  role       text NOT NULL CHECK (role IN ('user', 'assistant', 'tool')),
  text       text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (session_id, seq, role)
);

CREATE INDEX IF NOT EXISTS coach_turns_session_seq_idx
  ON public.coach_turns (session_id, seq);
CREATE INDEX IF NOT EXISTS coach_turns_user_created_idx
  ON public.coach_turns (user_id, created_at DESC);

REVOKE ALL ON public.coach_turns FROM anon, authenticated;

ALTER TABLE public.coach_turns ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "coach_turns_select_own" ON public.coach_turns;
CREATE POLICY "coach_turns_select_own"
  ON public.coach_turns FOR SELECT TO authenticated
  USING (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_turns_insert_own" ON public.coach_turns;
CREATE POLICY "coach_turns_insert_own"
  ON public.coach_turns FOR INSERT TO authenticated
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_turns_update_own" ON public.coach_turns;
CREATE POLICY "coach_turns_update_own"
  ON public.coach_turns FOR UPDATE TO authenticated
  USING (auth.uid() = user_id)
  WITH CHECK (auth.uid() = user_id);

DROP POLICY IF EXISTS "coach_turns_delete_own" ON public.coach_turns;
CREATE POLICY "coach_turns_delete_own"
  ON public.coach_turns FOR DELETE TO authenticated
  USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_turns TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_turns TO service_role;

-- ================================================================== coach_books
-- SHARED reference data — NO user_id. One row per source book (1-10).
-- Author spellings are the corrected ones (see the seed file header):
-- book 3 William B. Irvine, book 8 Michael A. Singer — matching the
-- closed book list already live in api/coach-reply.ts.
CREATE TABLE IF NOT EXISTS public.coach_books (
  book_id      int PRIMARY KEY CHECK (book_id BETWEEN 1 AND 10),
  slug         text NOT NULL UNIQUE,
  title        text NOT NULL,
  author       text NOT NULL,
  year         int,
  thesis       text,
  best_for     text,
  caution      text,
  borrow_link  text,
  how_to_use   text,
  session_arc  text,
  mastery_signs text
);

REVOKE ALL ON public.coach_books FROM anon, authenticated;

ALTER TABLE public.coach_books ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "coach_books_select_all" ON public.coach_books;
CREATE POLICY "coach_books_select_all"
  ON public.coach_books FOR SELECT TO authenticated
  USING (true);

GRANT SELECT ON public.coach_books TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_books TO service_role;

-- =============================================================== coach_concepts
-- SHARED reference data — NO user_id. One row per concept card (161).
-- slug is globally unique: '<book-slug>--<concept-name-slug>'.
-- practice is JSONB {homework, seven_day: [day x7]}.
-- search is a GENERATED tsvector over the teachable text; the GIN index
-- makes lookup_concept a ms-scale query with no embeddings and no new
-- service. Rows are seeded by data/seed/024_coach_concepts_seed.sql.
CREATE TABLE IF NOT EXISTS public.coach_concepts (
  id                   uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  book_id              int NOT NULL REFERENCES public.coach_books (book_id) ON DELETE CASCADE,
  concept_index        int NOT NULL,
  slug                 text NOT NULL UNIQUE,
  name                 text NOT NULL,
  core_idea            text NOT NULL,
  why_it_matters       text NOT NULL,
  coaching_move        text NOT NULL,
  primary_exercise     text NOT NULL,
  micro_practice       text NOT NULL,
  reflection_questions text[] NOT NULL DEFAULT '{}'::text[],
  coach_script         text NOT NULL,
  practice             jsonb NOT NULL DEFAULT '{}'::jsonb,
  measure              text NOT NULL,
  search               tsvector GENERATED ALWAYS AS (
    to_tsvector('english',
      coalesce(name, '') || ' ' ||
      coalesce(core_idea, '') || ' ' ||
      coalesce(why_it_matters, '') || ' ' ||
      coalesce(coaching_move, '') || ' ' ||
      coalesce(primary_exercise, '') || ' ' ||
      coalesce(coach_script, ''))
  ) STORED
);

CREATE INDEX IF NOT EXISTS coach_concepts_book_idx
  ON public.coach_concepts (book_id, concept_index);
CREATE INDEX IF NOT EXISTS coach_concepts_search_idx
  ON public.coach_concepts USING GIN (search);

REVOKE ALL ON public.coach_concepts FROM anon, authenticated;

ALTER TABLE public.coach_concepts ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS "coach_concepts_select_all" ON public.coach_concepts;
CREATE POLICY "coach_concepts_select_all"
  ON public.coach_concepts FOR SELECT TO authenticated
  USING (true);

GRANT SELECT ON public.coach_concepts TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.coach_concepts TO service_role;

-- ============================================================ lookup_concepts()
-- Ten-books retrieval in one call: plain-language query in, top cards out.
-- plainto_tsquery (not to_tsquery) so a model/client query can never
-- break the query with tsquery syntax — any words in, a ranked list out.
-- Called by the endpoints via PostgREST RPC with the service_role key
-- (service_role bypasses RLS; the tables are shared data, SELECT for
-- authenticated, writes service_role only — no user data is involved).
-- Returns the card fields the coach needs to teach, plus rank.
CREATE OR REPLACE FUNCTION public.lookup_concepts(q text, n int DEFAULT 3)
RETURNS TABLE (
  id uuid,
  book_id int,
  slug text,
  name text,
  book_title text,
  core_idea text,
  why_it_matters text,
  coaching_move text,
  primary_exercise text,
  micro_practice text,
  coach_script text,
  measure text,
  rank real
)
LANGUAGE sql STABLE SECURITY DEFINER
SET search_path = public
AS $$
  SELECT
    c.id, c.book_id, c.slug, c.name, b.title,
    c.core_idea, c.why_it_matters, c.coaching_move,
    c.primary_exercise, c.micro_practice, c.coach_script, c.measure,
    ts_rank(c.search, plainto_tsquery('english', q)) AS rank
  FROM public.coach_concepts c
  JOIN public.coach_books b ON b.book_id = c.book_id
  WHERE c.search @@ plainto_tsquery('english', q)
  ORDER BY rank DESC
  LIMIT LEAST(GREATEST(n, 1), 5);
$$;

REVOKE ALL ON FUNCTION public.lookup_concepts(text, int) FROM anon, authenticated;
GRANT EXECUTE ON FUNCTION public.lookup_concepts(text, int) TO service_role;

-- Verification (read-only; run after applying + seeding):
--   SELECT count(*) FROM public.coach_books;            -- 10 after seed
--   SELECT count(*) FROM public.coach_concepts;         -- 161 after seed
--   SELECT * FROM public.lookup_concepts('self love practice', 3);
--   -- second-user isolation: as user B, SELECT from coach_profile /
--   -- coach_turns must return zero rows of user A's data.
