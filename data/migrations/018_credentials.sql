-- Mews2 migration 018: credentials
-- Source: MASTER.xml data_model, table credentials (line 114), decision
-- d21 (line 475), and the secure_storage section (lines 194-202).
-- Added Dec 6, 2026 by d21, taking the model to 18 tables.
-- The Secure Vault. One row per stored key or login secret. Values are
-- encrypted at rest and never leave the server side; list and read calls
-- return metadata only, never a value.
-- encrypted_value is opaque server-side ciphertext (text holding the
-- encrypted blob). No database-level crypto is defined here: MASTER.xml
-- says only "encrypted at rest" and never names a mechanism, so the
-- column stores whatever the server-side capture flow encrypted. See
-- the gap doc for the open type question (text vs bytea).
-- Status values are exactly the four in the model. The secure_storage
-- rules mention marking a failed verification "failed", but "failed" is
-- NOT one of the four model values, so it is deliberately not in the
-- CHECK below; that wording gap is flagged in the gap doc for a ruling.
-- The daily maintenance job deletes deprecated keys server-side, so
-- service_role gets the same explicit DML privileges as authenticated.
-- Names are unique per service (secure_storage, "Names are unique per
-- service so a list never shows two identical rows"), scoped per user.

CREATE TABLE IF NOT EXISTS public.credentials (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id         uuid NOT NULL REFERENCES auth.users (id) ON DELETE CASCADE,
  service         text NOT NULL,
  custom_name     text NOT NULL,
  purpose         text NOT NULL,
  encrypted_value text NOT NULL,
  status          text NOT NULL DEFAULT 'active'
    CHECK (status IN ('active', 'expired', 'revoked', 'superseded')),
  created_at      timestamptz NOT NULL DEFAULT now(),
  last_used_at    timestamptz,
  expires_at      timestamptz
);

-- Names are unique per service, scoped per user. This index also serves
-- plain per-user lookups (user_id is leftmost), so no separate
-- user_id-only index is needed.
CREATE UNIQUE INDEX IF NOT EXISTS credentials_user_service_name_idx
  ON public.credentials (user_id, service, custom_name);

-- The daily maintenance job looks for deprecated keys by status; the
-- partial index keeps that scan cheap.
CREATE INDEX IF NOT EXISTS credentials_deprecated_idx
  ON public.credentials (user_id)
  WHERE status IN ('expired', 'revoked', 'superseded');

-- Safe pattern: revoke first, then RLS with policies, then grant only what
-- each role needs. Never GRANT ALL to anon or authenticated.
REVOKE ALL ON public.credentials FROM anon, authenticated;

ALTER TABLE public.credentials ENABLE ROW LEVEL SECURITY;

CREATE POLICY credentials_select_own ON public.credentials
  FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY credentials_insert_own ON public.credentials
  FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY credentials_update_own ON public.credentials
  FOR UPDATE USING (auth.uid() = user_id) WITH CHECK (auth.uid() = user_id);
CREATE POLICY credentials_delete_own ON public.credentials
  FOR DELETE USING (auth.uid() = user_id);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.credentials TO authenticated;
GRANT SELECT, INSERT, UPDATE, DELETE ON public.credentials TO service_role;
