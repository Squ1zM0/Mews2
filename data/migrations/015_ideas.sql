-- Mews2 migration 015: ideas
-- MASTER.xml data_model: ideas
-- Cards retire after about two weeks past the newest refresh or when done,
-- cancelled, or no longer applies.

CREATE TABLE IF NOT EXISTS public.ideas (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    title      text NOT NULL,
    body       text NOT NULL DEFAULT '',
    status     text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'built', 'retired', 'dismissed')),
    created_at timestamptz NOT NULL DEFAULT now(),
    retired_at timestamptz NULL
);

CREATE INDEX IF NOT EXISTS ideas_user_created_idx
    ON public.ideas (user_id, created_at DESC);

CREATE INDEX IF NOT EXISTS ideas_user_status_idx
    ON public.ideas (user_id, status);

CREATE INDEX IF NOT EXISTS ideas_retired_idx
    ON public.ideas (retired_at)
    WHERE retired_at IS NOT NULL;

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.ideas FROM anon, authenticated;

ALTER TABLE public.ideas ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY ideas_select_own ON public.ideas
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY ideas_insert_own ON public.ideas
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY ideas_update_own ON public.ideas
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY ideas_delete_own ON public.ideas
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.ideas TO authenticated;
