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
