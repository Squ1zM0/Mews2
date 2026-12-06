# Mews2 Library and Artifacts API

Micro-builder D5. Source of truth: `~/workspace/mews2/MASTER.xml`,
sections `data_model` and `api_surface`.

## Routes

| Route | Handler | Notes |
|---|---|---|
| `GET /api/library` | `src/bin/library.rs` | Files and artifacts. `?tab=files\|media`, `?q=text`. Items carry their Library actions: files get pin, share, download, delete; artifacts get share, unshare, download, delete. Trashed files are hidden. |
| `POST /api/files/upload` | `src/bin/upload.rs` | JSON `{ filename, mime, content_base64, kind }`. Kind is one of `chat upload`, `generated`, `artifact`, `space`. Object lands at `<user_id>/<kind>/<filename>` in the `files` bucket; a row is written to `files`. 25 MB decoded cap. Filenames may not contain a path. Returns `rel_path`. |
| `POST /api/artifacts/{slug}/share` | `src/bin/share.rs` | Publishes a web artifact at a public link. **Requires an approval.** First call (or a call with an unapproved `approval_id`) creates a pending approval and answers 409 `{ approval_required: true, approval_id }`. Re-post with the approved `approval_id` and the link is issued. Already-shared calls are idempotent. Sharing also prunes artifact versions to the newest 10. |
| `POST /api/artifacts/{slug}/unshare` | `src/bin/unshare.rs` | Revokes the public link at once. Needs no approval: taking a link down is the safe direction. The artifact, slug, and version history are untouched; re-sharing issues a fresh link. |

## Rules enforced here

- Every route requires a Supabase Auth session. The Bearer JWT is validated
  against `GET /auth/v1/user`, and the user's own JWT is passed through to
  PostgREST and Storage so RLS applies. The service role key is never used
  by these handlers.
- Stateless Vercel Functions, `vercel_runtime` v2, tokio. All state is in
  Supabase Postgres and Supabase Storage.
- Only the newest 10 artifact versions are kept (`MAX_VERSIONS = 10`,
  MASTER.xml probe p16). Versions live in `artifact_versions`
  (`artifact_id`, `version`, `request`, `created_at`); the S2 data-model
  agent owns that table, and `prune_artifact_versions` in `src/lib.rs`
  treats a missing table as a no-op rather than an error.
- Share links are `https://mews2.vercel.app/s/{slug}/{token}`
  (`PUBLIC_BASE_URL` overrides the base). The slug never changes, so the
  link is stable across re-shares. Visitors see the version last shared.

## Build

```sh
cargo check
cargo test
```

`cargo-check.log` in this directory holds the last `cargo check` output.

## Environment

- `SUPABASE_URL`, `SUPABASE_ANON_KEY` (required, server side only)
- `PUBLIC_BASE_URL` (optional, default `https://mews2.vercel.app`)

No real keys live in this directory. No account or live data was touched
while building these routes.
