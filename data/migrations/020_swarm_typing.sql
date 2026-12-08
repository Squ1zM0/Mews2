-- Mews2 migration 020: swarm_typing
-- Source: swarm direction Dec 8, 2026 — POST /api/typing, shared store
-- with the eyes heartbeat, /api/swarm-thread includes active typists.
-- One row per member, refreshed by a heartbeat while the member composes.
-- A signal is live for 15 seconds after its last heartbeat, then it is
-- stale and the feed stops reporting it. Typing is ephemeral: no history
-- is kept, and nothing here is a record of who said what.
--
-- Server-side only. The service role key writes it (POST /api/typing)
-- and reads it (GET /api/swarm-thread). No browser or anon access at
-- all: there is no user-owned row here, so there is no owner policy,
-- only the safe pattern — revoke, RLS, grant service_role alone.

CREATE TABLE IF NOT EXISTS public.swarm_typing (
  member     text PRIMARY KEY,
  updated_at timestamptz NOT NULL DEFAULT now()
);

-- Safe pattern: revoke first, then RLS, then grant only what each role
-- needs. Never GRANT ALL to anon or authenticated.
REVOKE ALL ON public.swarm_typing FROM anon, authenticated;

ALTER TABLE public.swarm_typing ENABLE ROW LEVEL SECURITY;

GRANT ALL ON public.swarm_typing TO service_role;

-- Old signals are noise after their window passes. Prune anything older
-- than one hour; the feed only ever looks back 15 seconds.
-- Run as a scheduled cleanup, not from the API.
