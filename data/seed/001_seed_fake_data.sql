-- Mews2 seed data: CLEARLY FAKE test data only.
-- Never run against production. Never run against a real user.
-- All names, emails, and text are invented. UUIDs are fixed test UUIDs
-- in the 11111111-2222-3333 range so they can never collide with real rows.
--
-- Prerequisite: the auth user below must already exist in auth.users
-- (create it via Supabase Auth sign-up with the fake email, then copy
-- its real id into the id below, or apply this seed with the service_role
-- key and accept that the users row is a placeholder for local testing).
-- If the auth user does not exist, the users insert will fail on its FK.
-- That failure is correct: a users row must never exist without its auth user.
--
-- Idempotent: every insert uses ON CONFLICT (id) DO NOTHING, so the
-- seed can be re-run safely.

BEGIN;

-- One fake user.
-- Fake email, fake name, fake agent. Nothing here belongs to a real person.
INSERT INTO public.users (id, email, display_name, agent_name, vibe, avatar_url, created_at)
VALUES (
  '11111111-1111-4111-8111-111111111111',
  'test-user@example.invalid',
  'Test User',
  'Test Agent',
  'truthful, blunt, friendly',
  NULL,
  now()
) ON CONFLICT (id) DO NOTHING;

-- One fake chat (the fake user's main chat).
INSERT INTO public.chats (id, user_id, title, kind, archived, pinned, created_at, updated_at, last_message_at)
VALUES (
  '22222222-2222-4222-8222-222222222222',
  '11111111-1111-4111-8111-111111111111',
  'Main chat',
  'main',
  false,
  false,
  now(),
  now(),
  now()
) ON CONFLICT (id) DO NOTHING;

-- Two fake messages in that chat. Fingerprints are fake stable hashes,
-- recorded BEFORE the send, per the fingerprint rule in MASTER.xml.
INSERT INTO public.messages (id, chat_id, role, body, attachments, fingerprint, created_at)
VALUES
  (
    '33333333-3333-4333-8333-333333333333',
    '22222222-2222-4222-8222-222222222222',
    'user',
    'Hello, this is a fake test message. Nothing here is real.',
    '[]'::jsonb,
    'seed-fingerprint-fake-message-1',
    now()
  ),
  (
    '44444444-4444-4444-8444-444444444444',
    '22222222-2222-4222-8222-222222222222',
    'assistant',
    'Hello, Test User. This is a fake test reply. Nothing here is real.',
    '[]'::jsonb,
    'seed-fingerprint-fake-message-2',
    now()
  )
ON CONFLICT (id) DO NOTHING;

-- One fake goal for the fake user.
INSERT INTO public.goals (id, user_id, title, description, status, parent_goal_id, created_at, completed_at)
VALUES (
  '55555555-5555-4555-8555-555555555555',
  '11111111-1111-4111-8111-111111111111',
  'Fake goal: finish the test project',
  'A fake goal used only to verify the goals table, its status, and its RLS policy. Not a real commitment.',
  'tracking',
  NULL,
  now(),
  NULL
) ON CONFLICT (id) DO NOTHING;

COMMIT;

-- Expected row counts after a clean run:
--   users: 1, chats: 1, messages: 2, goals: 1
-- Verify with:
--   SELECT 'users', count(*) FROM public.users
--   UNION ALL SELECT 'chats', count(*) FROM public.chats
--   UNION ALL SELECT 'messages', count(*) FROM public.messages
--   UNION ALL SELECT 'goals', count(*) FROM public.goals;
