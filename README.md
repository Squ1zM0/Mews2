# Mews2

Mews2 is Freddy's personal AI agent. It starts as a near copy of Muse and
all of its capabilities, and ends as a crazy clean implementation that is
nothing like Muse. Rust, not React. Hosted on Vercel. Brain: Nemotron 3.5
Lightning on NVIDIA's free tier, 40 requests per minute.

This repo is the Phase 1 parity build, assembled Dec 5, 2026 from the 28
micro-builder crates. Phase 1 is a clone of what Muse looks like and
does, as close to the T as possible. Divergence is Phase 3 only, never
Phase 1. The master document for the project is
`workspace/mews2/MASTER.xml` (LLM-first, sole source of truth). Read it
before changing anything architectural. `REPO-LAYOUT.md` documents how
this tree was assembled and what is still open before deploy.

## Repo layout

```
Mews2/
  Cargo.toml           Virtual workspace root (members below)
  Cargo.lock           Workspace lockfile, committed for reproducible builds
  vercel.json          Static dist/ plus api/ functions, SPA fallback
  .env.example         Env var NAMES only, never values
  REPO-LAYOUT.md       Assembly notes: scaffold resolution, open items
  api/                 Rust Vercel Functions, one crate per route group,
                       one [[bin]] handler per file, vercel_runtime v2
    chat/              POST /api/chat, chats CRUD, memory
    goals/             Goals list/create/entries/complete
    schedules/         Schedules list/create/enable/disable/stop/run
    approvals/         Approvals list/decide, activity
    library/           Library, file upload, artifact share/unshare
    feed/              Feed list/brief, ideas list/build, settings
    phase2/            Voice TTS and calls stubs (honest 501s, not Phase 1)
  core/                Server-side only, never from the browser
    client/            Nemotron 3.5 Lightning client (text)
    coding/            Poolside Laguna XS 2.1 client (code)
    vision/            Nemotron 3.5 Super VL client (vision)
    embed/             Nemotron 3.5 Embed 8B client (embeddings)
    limiter/           Central 40 RPM limiter, queue, backoff
    stop/              Stop token, checked before every dispatch
    router/            Routes each job to its specialist model client
    tests/             Integration tests (standalone workspace, vendored
                       copies of client/limiter/stop; excluded from root)
    cosmos-probe/      Docs-only evidence: Cosmos free-access catalog probe
  ui/app/              Assembled Leptos 0.8 CSR app (Trunk -> dist/)
    Trunk.toml         Trunk build config
    index.html         Trunk entry point
  ui-core/             Shell, chat UI, approval card, shared components
  ui-screens/          Settings a/b/c, library/goals/ideas tabs, feed panel
  data/migrations/     17 Supabase migrations, 001-017 in apply order,
                       RLS + explicit grants in the same file
  data/seed/           Fake seed data + RLS verification checklist
```

## How to run locally

Prerequisites: Rust stable toolchain, `cargo`, and Trunk
(`cargo install trunk`). No Node, no React, no JavaScript framework.

1. Clone the repo and copy the env template:

   ```sh
   git clone https://github.com/Squ1zM0/Mews2.git
   cd Mews2
   cp .env.example .env
   ```

2. Fill in `.env` with your own values (see Environment variables below).
   Never commit `.env`. Never paste a key into chat or a doc.

3. Start the frontend:

   ```sh
   cd ui/app
   trunk serve
   ```

   Trunk builds the Leptos app to `dist/` and serves it on
   http://localhost:8080 by default.

4. Run the API locally. The api/ handlers are Vercel Functions, one
   `[[bin]]` per route inside the `api/*` crates; run them through the
   Vercel CLI (`vercel dev`) or test each handler with
   `cargo run -p <crate> --bin <name>` where a local runner exists. The
   frontend talks to `/api/*` on the same origin. See REPO-LAYOUT.md:
   the top-level `api/*.rs` file layout Vercel routes on is a deploy-time
   mapping step, not yet done in this tree.

5. Check the whole workspace: `cargo check --workspace` from the repo
   root. The standalone `core/tests` crate is excluded from the workspace
   and is checked separately (see its own README and REPO-LAYOUT.md).

6. Apply the Supabase migrations in `data/migrations/` to your own Mews2
   Supabase project, in filename order (001-017). Every migration enables
   RLS and grants explicitly per role. Never run `GRANT ALL` to anon or
   authenticated. Then run the seed and the RLS checklist in `data/seed/`.

## How to deploy to Vercel

1. Create the Vercel project `mews2` and link it to the `Squ1zM0/Mews2`
   repo, main branch only. Vercel auto-deploys on push to main.
2. Set the environment variables in the Vercel dashboard (Production
   scope), names listed below. Keys live only in Vercel env vars and
   secure storage, never in the repo.
3. Push to main. Vercel builds the Trunk frontend to `dist/` and the
   Rust api/ functions, then deploys.
4. Verify the production deployment shows READY for the merged commit
   SHA before telling anyone it is done. A deploy counts only when
   production shows READY. If it failed, read the build logs and fix it.
5. Build output is captured to a file with its exit code checked before
   committing, never piped through a tool that masks failure
   (`npm run build` piped through `tail` hides a failed build).

## Environment variables

Names only. Values live in Vercel env vars or a local `.env` that is
never committed.

| Variable | What it is |
| --- | --- |
| `NVIDIA_API_KEY` | Own Mews2 NVIDIA API key, separate from MOTDH. App-level credential: one key on Freddy's account serving the whole app and all its users, never a per-user key. Server-side only, read only by the server-side LLM layer (`core/*`, `api/*`), never in the browser, the shipped bundle, or per-user storage. Set it in Vercel env vars (Production scope). No key exists in this repo; LLM paths stay dark until it lands. Nemotron 3.5 Lightning, endpoint `https://integrate.api.nvidia.com/v1/chat/completions`. |
| `SUPABASE_URL` | Mews2 Supabase project URL (new project, not VPT, not MOTDH). |
| `SUPABASE_ANON_KEY` | Mews2 Supabase anon key, for the browser client. |
| `SUPABASE_SERVICE_ROLE_KEY` | Mews2 Supabase service role key, server-side only, never in the browser or the frontend bundle. |

## Rules that do not bend

- Rust first, no React, no JS framework by default.
- Phase 1 UI is a clone of Muse, as close to the T as possible. Check
  every screen side by side against its capture in
  `workspace/mews2/ui-captures/` on a phone before calling it done.
- 40 requests per minute is the whole-app ceiling, requests not tokens.
  Every agent turn, subagent, retry, and background job draws from it.
- Stop is a first-class server-side token, checked BEFORE every dispatch.
  A dispatch already sent is not recalled; stop only prevents the next
  step.
- A send counts only when the message is visibly in the thread. A deploy
  counts only when production shows READY.
- Secrets never go in chat, docs, or code.
- NVIDIA free tier is build and test only, per its prototyping and
  testing terms. No wider launch on the free tier.
