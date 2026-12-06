# Mews2 seed data

`001_seed_fake_data.sql` is clearly fake test data only: one fake user
(`test-user@example.invalid`), one fake main chat, two fake messages, one
fake goal. Fixed test UUIDs in the `11111111-2222-3333` range, so they can
never collide with real rows. It is idempotent (`ON CONFLICT (id) DO
NOTHING`) and safe to re-run. Never run it against production, never
against a real user.

The seed requires the fake auth user to exist in `auth.users` first
(create it via Supabase Auth sign-up with the fake email). The `users`
insert will fail without it, and that failure is correct: a `users` row
must never exist without its auth user.

Apply the 17 migrations in `../migrations/` first, in filename order,
then this seed, then run the second-user isolation test in
`RLS-CHECKLIST.md`. A migration set is not done until that test passes.
