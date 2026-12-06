-- Mews2 migration 012: artifacts
-- MASTER.xml data_model: artifacts
-- Sharing makes a public link; unsharing revokes it. Visitors see the version
-- last shared; edits reach visitors only on re-share. Only the newest 10
-- versions are kept (enforced in the API layer, see api_surface).

CREATE TABLE IF NOT EXISTS public.artifacts (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    slug        text NOT NULL,
    name        text NOT NULL,
    kind        text NOT NULL CHECK (kind IN ('document', 'pdf', 'deck', 'sheet', 'web_static', 'web_fullstack')),
    share_url   text NULL,
    shared      boolean NOT NULL DEFAULT false,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS artifacts_user_slug_idx
    ON public.artifacts (user_id, slug);

CREATE INDEX IF NOT EXISTS artifacts_user_updated_idx
    ON public.artifacts (user_id, updated_at DESC);

CREATE INDEX IF NOT EXISTS artifacts_shared_idx
    ON public.artifacts (shared)
    WHERE shared = true;

-- Keep updated_at current on every edit.
CREATE OR REPLACE FUNCTION public.artifacts_touch_updated_at()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$;

DROP TRIGGER IF EXISTS artifacts_touch_updated_at ON public.artifacts;
CREATE TRIGGER artifacts_touch_updated_at
    BEFORE UPDATE ON public.artifacts
    FOR EACH ROW EXECUTE FUNCTION public.artifacts_touch_updated_at();

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.artifacts FROM anon, authenticated;

ALTER TABLE public.artifacts ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY artifacts_select_own ON public.artifacts
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY artifacts_insert_own ON public.artifacts
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY artifacts_update_own ON public.artifacts
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY artifacts_delete_own ON public.artifacts
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.artifacts TO authenticated;
