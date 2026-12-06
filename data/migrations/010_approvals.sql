-- Mews2 migration 010: approvals
-- Source: MASTER.xml data_model, table approvals.
-- Timed out is a real terminal state, not a denial. A pending approval
-- blocks the action it gates and nothing else.
-- Voice authorization fields (decision d15, Phase 2 calls): record shape
-- settled in Phase 1. All nullable; ordinary approvals carry no voice
-- fields. voice_snippet_url is a Supabase Storage reference to the short
-- consent snippet recorded at the authorization moment only; no other call
-- audio is recorded. grant_scope is one_time or standing, per the user's
-- words at grant time. scope_text says what the grant covers; granted_for
-- names the specific instance and call; revoked_at marks a revoked
-- standing grant (revocation takes effect immediately).

CREATE TABLE IF NOT EXISTS public.approvals (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id     uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  action      text NOT NULL,
  target      text NOT NULL,
  status      text NOT NULL DEFAULT 'pending'
    CHECK (status IN ('pending', 'approved', 'denied', 'timed_out')),
  decided_at  timestamptz,
  decided_by  text,
  expires_at  timestamptz,
  voice_snippet_url text,
  grant_scope     text CHECK (grant_scope IN ('one_time', 'standing')),
  scope_text      text,
  granted_for     text,
  revoked_at      timestamptz,
  created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS approvals_user_id_idx ON public.approvals (user_id);
CREATE INDEX IF NOT EXISTS approvals_status_idx ON public.approvals (status)
  WHERE status = 'pending';
CREATE INDEX IF NOT EXISTS approvals_standing_idx ON public.approvals (user_id)
  WHERE grant_scope = 'standing' AND revoked_at IS NULL;

REVOKE ALL ON public.approvals FROM anon, authenticated;

ALTER TABLE public.approvals ENABLE ROW LEVEL SECURITY;

CREATE POLICY approvals_select_own ON public.approvals
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY approvals_insert_own ON public.approvals
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY approvals_update_own ON public.approvals
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY approvals_delete_own ON public.approvals
  FOR DELETE USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.approvals TO authenticated;
GRANT ALL ON public.approvals TO service_role;
