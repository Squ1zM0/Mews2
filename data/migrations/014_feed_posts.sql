-- Mews2 migration 014: feed_posts
-- MASTER.xml data_model: feed_posts
-- Posts are authored fresh under the current brief; a brief edit starts a fresh
-- post, published posts never rewrite. Delete is permanent, there is no trash
-- for feed units.

CREATE TABLE IF NOT EXISTS public.feed_posts (
    id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id       uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    title         text NOT NULL,
    body          text NOT NULL DEFAULT '',
    brief_version int NOT NULL DEFAULT 1 CHECK (brief_version >= 1),
    status        text NOT NULL DEFAULT 'published' CHECK (status IN ('published', 'deleted')),
    created_at    timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS feed_posts_user_created_idx
    ON public.feed_posts (user_id, created_at DESC);

CREATE INDEX IF NOT EXISTS feed_posts_user_status_idx
    ON public.feed_posts (user_id, status);

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.feed_posts FROM anon, authenticated;

ALTER TABLE public.feed_posts ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY feed_posts_select_own ON public.feed_posts
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY feed_posts_insert_own ON public.feed_posts
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY feed_posts_update_own ON public.feed_posts
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY feed_posts_delete_own ON public.feed_posts
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.feed_posts TO authenticated;
