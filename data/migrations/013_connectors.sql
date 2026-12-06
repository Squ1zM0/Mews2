-- Mews2 migration 013: connectors
-- MASTER.xml data_model: connectors
-- View means connected, Connect means not connected, matching the live Muse list.
-- OAuth tokens and credentials are never stored here; this table is status only.

CREATE TABLE IF NOT EXISTS public.connectors (
    id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id      uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
    provider     text NOT NULL,
    status       text NOT NULL DEFAULT 'not_connected' CHECK (status IN ('connected', 'not_connected')),
    scopes       jsonb NOT NULL DEFAULT '[]'::jsonb,
    connected_at timestamptz NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS connectors_user_provider_idx
    ON public.connectors (user_id, provider);

CREATE INDEX IF NOT EXISTS connectors_user_status_idx
    ON public.connectors (user_id, status);

-- No auto-grants: revoke everything first, then grant only what each role needs.
REVOKE ALL ON public.connectors FROM anon, authenticated;

ALTER TABLE public.connectors ENABLE ROW LEVEL SECURITY;

-- Owner-only policies: a user reads, inserts, updates, and deletes only their own rows.
CREATE POLICY connectors_select_own ON public.connectors
    FOR SELECT USING (auth.uid() = user_id);

CREATE POLICY connectors_insert_own ON public.connectors
    FOR INSERT WITH CHECK (auth.uid() = user_id);

CREATE POLICY connectors_update_own ON public.connectors
    FOR UPDATE USING (auth.uid() = user_id)
    WITH CHECK (auth.uid() = user_id);

CREATE POLICY connectors_delete_own ON public.connectors
    FOR DELETE USING (auth.uid() = user_id);

-- Authenticated users reach the table only through the RLS policies above.
-- Anon gets nothing.
GRANT SELECT, INSERT, UPDATE, DELETE ON public.connectors TO authenticated;
