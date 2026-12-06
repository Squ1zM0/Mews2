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
