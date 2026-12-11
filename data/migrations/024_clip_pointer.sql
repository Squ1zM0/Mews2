-- Mews2 migration 024: clip_pointer
-- Live voice chat clip tunnel pointer (Freddy, Dec 11 2026: move the
-- pointer to Supabase so repoints are a row update, not a GitHub commit
-- that triggers a Vercel build). One row, id = 1, holding the same JSON
-- shape ui/app/clip-tunnel.json carries: {clip, health, twin?,
-- endpoints[], updated_at}.
--
-- Reads are public: the tunnel URL is already public in the GitHub
-- pointer file, and the voice page reads it before sign-in. Writes are
-- service_role only, through POST /api/clip-pointer, which verifies an
-- Ed25519 signature from the clip-chain publisher before updating.
--
-- Safe pattern: revoke first, then RLS with policies, then grant only
-- what each role needs. Never GRANT ALL to anon or authenticated.

CREATE TABLE IF NOT EXISTS public.clip_pointer (
  id         int PRIMARY KEY CHECK (id = 1),
  pointer    jsonb NOT NULL,
  updated_at timestamptz NOT NULL DEFAULT now()
);

REVOKE ALL ON public.clip_pointer FROM anon, authenticated;

ALTER TABLE public.clip_pointer ENABLE ROW LEVEL SECURITY;

GRANT SELECT ON public.clip_pointer TO anon, authenticated;

DROP POLICY IF EXISTS clip_pointer_public_read ON public.clip_pointer;
CREATE POLICY clip_pointer_public_read
  ON public.clip_pointer
  FOR SELECT
  TO anon, authenticated
  USING (true);

GRANT SELECT, INSERT, UPDATE, DELETE ON public.clip_pointer TO service_role;

-- Seed with the pointer live on GitHub main at migration time
-- (2026-12-11T12:11:29Z). Readers take the freshest copy by
-- pointer.updated_at across Supabase and GitHub, and the publisher
-- dual-writes both during cutover, so a stale seed cannot win.
INSERT INTO public.clip_pointer (id, pointer, updated_at)
VALUES (
  1,
  '{"clip":"https://kzour-2a04-4e41-4-6425--5b52-e425.run.pinggy-free.link/clip","health":"https://kzour-2a04-4e41-4-6425--5b52-e425.run.pinggy-free.link/health","twin":"https://dtczf-2a04-4e41-0-276--a9bc-276.free.pinggy.net/clip","endpoints":[{"url":"https://kzour-2a04-4e41-4-6425--5b52-e425.run.pinggy-free.link/clip","provider":"pinggy"},{"url":"https://ifiuc-2a04-4e41-0-276--a9bc-276.run.pinggy-free.link/clip","provider":"pinggy2"}],"updated_at":"2026-12-11T12:11:29Z"}'::jsonb,
  now()
)
ON CONFLICT (id) DO UPDATE
  SET pointer = EXCLUDED.pointer, updated_at = now();
