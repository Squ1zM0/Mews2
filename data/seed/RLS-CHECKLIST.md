# RLS verification checklist: second-user isolation test

Rule from MASTER.xml: every table carries `user_id` and RLS restricts
rows to that user. No table is readable or writable by `anon`. Service
role access is server-side only, never from the browser.

A migration set is not done until this test passes on every table. Run
it on a throwaway project with the seed applied, never on production,
never against a real user.

## Setup

1. Apply all migration groups in order (see `README.md` in this directory).
2. Apply the seed: `seed/001_seed_fake_data.sql`.
   This creates fake user A: `11111111-1111-4111-8111-111111111111`
   (`test-user@example.invalid`), with 1 chat, 2 messages, 1 goal.
3. Create a second fake auth user B via Supabase Auth sign-up with
   `test-user-two@example.invalid`. Note B's auth id. B owns nothing.

## The test

Run each step as B, through the app's normal authenticated path (the
anon key plus B's session JWT), never with the service role key. The
service role bypasses RLS by design, so a test run with it proves nothing.

For every user-owned table (`users`, `chats`, `messages`, `memory`,
`people`, `goals`, `goal_entries`, `schedules`, `schedule_runs`,
`approvals`, `files`, `artifacts`, `connectors`, `feed_posts`, `ideas`):

- [ ] **Read, own rows:** B selects from the table and gets only B's own
      rows (zero rows if B owns nothing).
- [ ] **Read, other user's rows:** B selects with A's `user_id` in the
      filter and gets zero rows. B must not read A's chat, messages, goal,
      or any other row.
- [ ] **Write, other user's rows:** B tries to insert a row with A's
      `user_id` and it fails. B tries to update or delete one of A's rows
      and it affects zero rows.
- [ ] **Write, own rows:** B inserts a row with B's own `user_id` and it
      succeeds; B updates and deletes that row and both succeed.
- [ ] **Anon:** with no session at all, a select on the table fails or
      returns zero rows. `anon` reads nothing.

Concrete spot checks (run as B, expect zero rows each time):

```sql
-- A's chat must be invisible to B
SELECT count(*) FROM public.chats
 WHERE user_id = '11111111-1111-4111-8111-111111111111';
-- expected: 0

-- A's messages must be invisible to B
SELECT count(*) FROM public.messages
 WHERE chat_id = '22222222-2222-4222-8222-222222222222';
-- expected: 0

-- A's goal must be invisible to B
SELECT count(*) FROM public.goals
 WHERE user_id = '11111111-1111-4111-8111-111111111111';
-- expected: 0
```

And the matching write check (run as B, expect failure / zero rows affected):

```sql
-- B must not be able to insert a row owned by A
INSERT INTO public.goals (id, user_id, title, status)
VALUES (gen_random_uuid(), '11111111-1111-4111-8111-111111111111', 'B stealing A goal', 'tracking');
-- expected: RLS policy violation, insert rejected

-- B must not be able to delete A's goal
DELETE FROM public.goals
 WHERE id = '55555555-5555-4555-8555-555555555555';
-- expected: 0 rows affected
```

## Pass criteria

- All 17 tables pass all five checks above. The two runtime tables (rate_limit_events, stop_tokens) are covered by the same checks: B's select on each returns 0, and B's insert or delete on A's rows is rejected.
- The three spot-check selects return 0 as B.
- The insert is rejected and the delete affects 0 rows as B.
- `users` is special: B reads only B's own `users` row, never A's.
  A user reads and writes only their own row.

## If a check fails

Do not work around it in the app. Fix the policy in the migration file
that created the table, re-apply that migration to the throwaway project,
and re-run the whole checklist. A table that leaks across users is a
blocking defect: stop, fix, re-test. Never ship with a known RLS gap.

## Cleanup

Delete both fake auth users and their rows when the test is done, or
drop and recreate the throwaway project. Fake test data must never be
left in a project that later becomes real.
