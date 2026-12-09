-- Mews2 migration 022: debug_logs
-- Debug snapshots for the Live Voice Chat life coach
-- (ui/app/live-voice-chat.html), via POST /api/debug-log.ts.
-- Added Dec 9, 2026. The page sends a compact snapshot every 3 coach
-- turns and immediately on error events (brain failure/timeout, clip
-- timeout or fallback to the device voice, no-reply stall), and the full
-- log when Freddy taps Send Debug. Cobalt reads them back with action
-- "get_logs". Kind 'manual' is the full tapped log, 'auto' is the
-- every-3-turns snapshot, 'error' is an error-event snapshot.
-- The voice page has no signed-in user: the serverless endpoint talks to
-- PostgREST with the service_role key server-side, so this table has no
-- user_id column and no per-user policies. Anon and authenticated get
-- nothing; only service_role gets explicit grants.
--
-- Safe pattern: revoke first, then RLS with policies, then grant only
-- what each role needs. Never GRANT ALL to anon or authenticated.
-- (Same 2026-10-30 Supabase rule as VPT: new tables get NO auto-grants.)

CREATE TABLE IF NOT EXISTS public.debug_logs (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  created_at  timestamptz NOT NULL DEFAULT now(),
  kind        text NOT NULL DEFAULT 'auto'
    CHECK (kind IN ('manual', 'auto', 'error')),
  text        text NOT NULL
);

-- Newest snapshots first.
CREATE INDEX IF NOT EXISTS debug_logs_created_idx
  ON public.debug_logs (created_at DESC);

REVOKE ALL ON public.debug_logs FROM anon, authenticated;

ALTER TABLE public.debug_logs ENABLE ROW LEVEL SECURITY;

-- No per-user policies: the voice page is unauthenticated and the
-- endpoint uses the service_role key server-side (service_role bypasses
-- RLS). Anon/authenticated hold no grants and no policies, so the table
-- is not reachable from the browser or any client key.
GRANT SELECT, INSERT, DELETE ON public.debug_logs TO service_role;
