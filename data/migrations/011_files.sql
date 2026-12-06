-- Mews2 migration 011: files
-- MASTER.xml data_model: files
-- Workspace files live in Supabase Storage; this table is the metadata index.
-- Trashed files are recoverable about 30 days, then hard deleted.

CREATE TABLE IF NOT EXISTS public.files (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id     uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    rel_path    text NOT NULL,
    kind        text NOT NULL CHECK (kind IN ('chat upload', 'generated', 'artifact', 'space')),
    size        bigint NOT NULL DEFAULT 0 CHECK (size >= 0),
    mime        text NOT NULL DEFAULT 'application/octet-stream',
    created_at  timestamptz NOT NULL DEFAULT now(),
    trashed_at  timestamptz NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS files_user_path_idx
    ON public.files (user_id, rel_path)
    WHERE trashed_at IS NULL;

CREATE INDEX IF NOT EXISTS files_user_created_idx
    ON public.files (user_id, created_at DESC);

CREATE INDEX IF NOT EXISTS files_trashed_idx
    ON public.files (trashed_at)
    WHERE trashed_at IS NOT NULL;

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.files FROM anon, authenticated;

ALTER TABLE public.files ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY files_select_own ON public.files
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY files_insert_own ON public.files
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY files_update_own ON public.files
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY files_delete_own ON public.files
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.files TO authenticated;
