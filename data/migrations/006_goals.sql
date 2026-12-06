-- Mews2 migration 006: goals
-- Source: MASTER.xml data_model, table goals.
-- Durable milestones. Status tracking or completed; complete instead of
-- delete (delete only on explicit user request or creation by mistake).
-- parent_goal_id gives exactly ONE level of subgoals: a goal whose parent
-- is itself a subgoal is rejected by the trigger below.
-- Supabase rule (AGENTS.md 2026-10-30): explicit grants and RLS policies
-- in the same migration. Never GRANT ALL to anon or authenticated.

CREATE TABLE IF NOT EXISTS public.goals (
  id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  title text NOT NULL,
  description text,
  status text NOT NULL DEFAULT 'tracking'
    CHECK (status IN ('tracking', 'completed')),
  parent_goal_id uuid REFERENCES public.goals (id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  completed_at timestamptz
);

CREATE INDEX IF NOT EXISTS goals_user_id_idx ON public.goals (user_id);
CREATE INDEX IF NOT EXISTS goals_parent_idx ON public.goals (parent_goal_id);
CREATE INDEX IF NOT EXISTS goals_status_idx ON public.goals (user_id, status);

-- Exactly one level of subgoals: a parent must be a top-level goal
-- (its own parent_goal_id is NULL). A subgoal cannot have children.
CREATE OR REPLACE FUNCTION public.goals_enforce_one_level()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
  IF NEW.parent_goal_id IS NOT NULL THEN
    IF EXISTS (
      SELECT 1 FROM public.goals
      WHERE id = NEW.parent_goal_id AND parent_goal_id IS NOT NULL
    ) THEN
      RAISE EXCEPTION 'goals support exactly one level of subgoals: parent % is itself a subgoal', NEW.parent_goal_id;
    END IF;
    IF NEW.parent_goal_id = NEW.id THEN
      RAISE EXCEPTION 'a goal cannot be its own parent';
    END IF;
  END IF;
  RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS goals_one_level ON public.goals;
CREATE TRIGGER goals_one_level
  BEFORE INSERT OR UPDATE OF parent_goal_id ON public.goals
  FOR EACH ROW EXECUTE FUNCTION public.goals_enforce_one_level();

-- completed_at is set exactly when status becomes completed, cleared
-- when a completed goal is reopened to tracking.
CREATE OR REPLACE FUNCTION public.goals_sync_completed_at()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
  IF NEW.status = 'completed' AND OLD.status <> 'completed' THEN
    NEW.completed_at := now();
  ELSIF NEW.status = 'tracking' THEN
    NEW.completed_at := NULL;
  END IF;
  RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS goals_completed_at ON public.goals;
CREATE TRIGGER goals_completed_at
  BEFORE UPDATE OF status ON public.goals
  FOR EACH ROW EXECUTE FUNCTION public.goals_sync_completed_at();

-- RLS on, owner-only.
ALTER TABLE public.goals ENABLE ROW LEVEL SECURITY;

CREATE POLICY goals_select_own ON public.goals
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY goals_insert_own ON public.goals
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY goals_update_own ON public.goals
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY goals_delete_own ON public.goals
  FOR DELETE USING (auth.uid() = user_id);

-- Explicit grants only. Anon gets nothing; authenticated gets only
-- the operations the app needs, and RLS restricts them to owned rows.
REVOKE ALL ON public.goals FROM anon, authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.goals TO authenticated;
