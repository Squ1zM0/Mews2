# Mews2 repo layout

> Layout change, fix pass 5, Dec 5, 2026: the 7 API crates moved from
> `api/` to `crates/` (same depth, so every relative `path = "../.."`
> dependency still resolves unchanged). `api/` now holds exactly one
> file, the catch-all dispatcher `api/[...route].rs`, which includes
> the handler sources via `#[path = "../crates/..."]`. Reason: Vercel's
> Rust runtime turns every file matching `api/**/*.rs` into a Function
> and tried to build `api/approvals/src/bin/activity.rs` as its own
> binary. `autobins = false` in every API crate (and the UI demo
> crates) plus the removal of the two explicit UI `[[bin]]`s also make
> `api-dispatcher` the only bin in the whole workspace. References to
> `api/*` crate paths elsewhere in this document describe the pre-move
> layout; read them as `crates/*` now.

Assembly date: Dec 5, 2026. Source: the 28 micro-builder crates in
`~/workspace/mews2/build/`, built Dec 5, 2026 against
`~/workspace/mews2/MASTER.xml` (sole source of truth). This repo is a
copy-and-tie-together job: no handler logic, no component, and no
migration was rewritten. The only files authored here are the workspace
root (`Cargo.toml`, `Cargo.lock`), this document, the rewritten
`README.md` layout section, the extended `.gitignore`, and
`data/migrations/README.md`. Everything else is copied source.

## Design rule

Keep the build tree's relative layout (`api/`, `core/`, `ui/`,
`ui-core/`, `ui-screens/`, `data/`) so every `path = "../../..."`
dependency in the crates keeps working with zero edits to any
`Cargo.toml`. The one structural change is the data migrations, which
were five separately numbered groups and are now one flat `001`-`017`
sequence (see below).

## What was copied, and what was not

Copied, source only:

- `api/` — all 7 crates (approvals, chat, feed, goals, library,
  phase2, schedules), including `api/chat/sql/required_tables.sql`
  (historical reference for the runtime migrations) and
  `api/schedules/math-check/` (verification harness, excluded from the
  workspace, see below).
- `core/` — client, coding, embed, limiter, router, stop, vision,
  tests (standalone, see below), cosmos-probe (`FINDINGS.md` only, it
  was never a crate).
- `ui/app/` — the assembled Leptos 0.8 app (`Trunk.toml`, `index.html`,
  `style.css`, `src/lib.rs`) plus `ui/README.md` (the Leptos 0.8 pin
  note from integration I1).
- `ui-core/` — approval, chat, shared, shell (each with its own
  `Trunk.toml`/`index.html` standalone harness, kept as built).
- `ui-screens/` — feed-panel, settings-a, settings-b, settings-c, tabs.
- `data/` — restructured into `data/migrations/` (17 files) and
  `data/seed/` (seed SQL + RLS checklist).
- `vercel.json`, `.env.example` — from `scaffold/deploy/`, unchanged.
- `README.md`, `.gitignore` — from `scaffold/docs/`, layout section
  rewritten for the real tree, gitignore extended.

NOT copied, deliberately:

- `target/` everywhere, `.cargo-home` everywhere, `toolchain/`,
  `toolchain-dl/`, `.toolchain/`, `.rust-local/`, `.rust-dl/` — build
  machine artifacts. The standalone Rust 1.100.1 toolchain the
  builders used lives at `~/workspace/mews2/build/toolchain/` and is
  not part of this repo; CI/Vercel bring their own toolchain.
- `*.log` — per-crate build/check logs. They are evidence of the
  Dec 5 verification, not source. (Kept in `build/`.)
- Per-crate `Cargo.lock` files — one fresh workspace `Cargo.lock` is
  generated at the root instead. One exception: `core/tests/Cargo.lock`
  is kept, because that crate is a standalone workspace (see below)
  and its lock is the record of the dependency set its 4 integration
  tests were verified against.
- `scaffold/workspace/` — the A1 placeholder workspace. See
  "A1 scaffold resolution" below. It is not in this repo at all.

## A1 scaffold resolution: `members = ["web", "api"]` vs the real tree

The A1 scaffold (`build/scaffold/workspace/`) declared a workspace of
`["web", "api"]` with a Leptos 0.7 placeholder app in `web/` and a
hello-only `api/` crate. The real tree supersedes both members:

- `web/` is replaced by `ui/app/`, the assembled app from integration
  I1: Leptos 0.8 (pinned Dec 5, nine crates, five already 0.8, four
  bumped with zero code changes), mounting `ui-core/*` and
  `ui-screens/*` as path dependencies. The A1 `web/` crate stays at
  0.7 and is a placeholder hello app; it is not an assembly member and
  is not copied. Do not revive it.
- `api/` is replaced by the seven `api/*` crates from the D builders
  (D1 chat, D2 goals, D3 schedules, D4 approvals, D5 library, D6 feed,
  D7 phase2 stubs), each with one `[[bin]]` per route. The A1 `api/`
  crate (hello only) is superseded and not copied.
- `build/ui/Cargo.toml` (workspace, `members = ["app"]`) is dropped:
  a crate can belong to exactly one workspace, and `ui/app` is a
  member of this root workspace now. Its comment about "members must
  sit below the workspace root" is obsolete — the root moved up to the
  repo root, which is exactly the move the comment rejected for
  `build/` (there the unrelated crates would have joined; here every
  crate under the root is a Mews2 crate).

## A2 deploy scaffold resolution, and the one open item

The A2 scaffold (`build/scaffold/deploy/`) is the verified Vercel
shape: `vercel.json` (`outputDirectory: dist`, `/api` rewrites, SPA
fallback to `/index.html`), `.env.example`, and a hello handler
written against `vercel_runtime` v2.4.1. `vercel.json` and
`.env.example` are copied unchanged. The hello handler itself is not
copied: the D crates already contain every route handler, and
duplicating `hello.rs` as a second handler would add a route nobody
asked for.

### Vercel function mapping, open item

Vercel's official Rust runtime (public beta, verified Dec 5 against
Vercel's docs) routes on files in a top-level `api/` directory, with
each file declared as a `[[bin]]` in the root `Cargo.toml`
(`[[bin]] name = "hello" path = "api/hello.rs"` in the A2 scaffold).
This repo's root is a virtual workspace, so it cannot declare
`[[bin]]`s, and the handlers live as `[[bin]]`s inside the `api/*`
crates instead (one handler per file, `vercel_runtime` v2, unchanged).
That is the right shape for `cargo check --workspace`, but it is NOT
yet the shape Vercel builds: there is no top-level `api/*.rs` file
tree in this repo, and no root `[[bin]]` entries pointing at one.

This is an explicit open item for the deploy step, not a silent gap:
either (a) add a thin root package with one `[[bin]]` per route whose
`api/*.rs` files call into the crate libs, or (b) confirm the Vercel
Rust runtime builds workspace-member bins and point it at them, or
(c) set Vercel's root directory / build command to cover the
workspace. Do not guess which one; verify against the live Vercel
Rust runtime docs at deploy time. Until that is decided, `vercel.json`
ships as written (the `/api` rewrite is a pass-through and is harmless
with no functions yet), and nothing in this repo claims the Vercel
build has been verified. A deploy counts only when production shows
READY for the merged commit SHA.

Second, related mismatch, also open: `vercel.json` sets
`outputDirectory: dist` (repo root), but Trunk builds the frontend
into `ui/app/dist/`, not root `dist/`. The deploy step must either
change `outputDirectory` to `ui/app/dist`, add a `buildCommand` that
runs `trunk build` in `ui/app` and copies the output to root `dist/`,
or both — and must also provide Trunk itself in the Vercel build
image (it is not installed there by default). Do not edit
`vercel.json` for this until the build command is decided; the file
is kept exactly as the A2 scaffold wrote it.

## Workspace membership notes

- `core/tests` is excluded from the root workspace. It declares its
  own `[workspace]` with vendored copies of client/limiter/stop under
  `vendor/`, deliberately standalone so a workspace root elsewhere
  never swallows it. Check it separately:
  `cargo check -p mews2_core_tests --manifest-path core/tests/Cargo.toml`.
  Its `Cargo.lock` is kept for that reason.
- `api/schedules/math-check` is excluded. Verification harness only:
  a verbatim copy of the pure scheduling math from
  `api/schedules/src/lib.rs`, so the next-occurrence unit tests run
  against a chrono-only tree.
- `core/cosmos-probe/` is docs only (`FINDINGS.md`): the catalog probe
  proving Cosmos3 Nano carries the Free Endpoint label on the same
  `nvapi-` key. It is not a crate and not a workspace member.
- Several crates carry their own `[profile.release]` (lto, opt-level
  `z`/`s`). Cargo ignores non-root profiles with a warning; the root
  `[profile.release]` (lto, opt-level `z`, `codegen-units = 1`, from
  the A1 scaffold) governs release builds.

## Data migrations

Five builder groups became one flat sequence in `data/migrations/`:

- core 0001-0004 -> 001-004 (users, chats, messages, memory)
- goals 001-003 -> 005-007 (people, goals, goal_entries)
- schedules 001-003 -> 008-010 (schedules, schedule_runs, approvals)
- content 0001-0005 -> 011-015 (files, artifacts, connectors,
  feed_posts, ideas)
- runtime 001-002 -> 016-017 (rate_limit_events, stop_tokens)

Header comments inside each file were renumbered to match. One doc
error was corrected in the move: the seed README in `build/data/`
listed `people` under the core group; it was built in the goals group
(B2) and is filed there (005). See `data/migrations/README.md` for
the apply order, the FK reasons, and the verification the builders
did. SQL was verified by review only — no migration has ever run
against a live project.

## NVIDIA API key scoping (Freddy, Dec 5, 2026)

The NVIDIA API key is an app-level credential: one key on Freddy's
account serving the whole app and all its users, not a per-user key.
It lives server-side only in Vercel env vars (`NVIDIA_API_KEY`), read
only by the server-side LLM layer (`core/*` clients, `api/*`
handlers, via `std::env::var("NVIDIA_API_KEY")`), never in the
browser, the shipped bundle, or per-user storage. No key exists in
this repo and no key value has ever been recorded in any file: the
only references are the env var NAME in code/docs and the
`nvapi-` prefix mentioned in `core/cosmos-probe/FINDINGS.md` as
documentation of the key format. The assembly check greps the whole
tree (and the Trunk `dist/` output, when built) for the literal
`nvapi-` and for `NVIDIA_API_KEY`, and classifies every hit as
server-side or client-side. Zero hits in client-side code or `dist/`
is a hard requirement; any hit there is a push blocker.

## Verification (assembly check, Dec 5, 2026)

- Secret grep over the assembled tree (patterns: `nvapi-` literals,
  `sk-` keys, JWT `eyJ` blobs, `password`/`api_key`/`secret`/`token`
  assignments with values): exactly ONE hit, and it is not a secret —
  `core/cosmos-probe/FINDINGS.md:145`, the doc placeholder
  `` Authorization: Bearer <nvapi-key> `` in a quoted example request
  body. No key value, no JWT, no password, no token value anywhere in
  the tree. Nothing was removed; there was nothing to remove.
  (`.env.example` verified byte-for-byte with `od -c`: the
  `NVIDIA_API_KEY=` line carries an empty value.)
- `NVIDIA_API_KEY` / `nvapi-` classification grep: full hit list in
  the assembly report. Every hit is server-side (`core/*` clients,
  `api/chat/src/nemotron.rs`, `.env.example`, root `README.md`,
  `REPO-LAYOUT.md`, per-crate READMEs) or a doc mention of the key
  format (`core/cosmos-probe/FINDINGS.md`). ZERO hits in `ui/*`,
  `ui-core/*`, `ui-screens/*`. No `dist/` existed at grep time; the
  Trunk-output grep is part of the Trunk result below.
- `cargo check` on the root workspace with the standalone Rust
  1.100.1 toolchain (`~/workspace/mews2/build/toolchain/bin`) and an
  isolated `CARGO_HOME` at `.cargo-home/` (gitignored, seeded from
  the builders' registry caches, not committed): **exit 0**,
  2m 40s, all 24 member crates checked (7 api, 7 core, 10 ui),
  zero errors. Only warnings: non-root `[profile.release]` notices
  and 2 unused deps in `api/feed` (`chrono`, `uuid`). Fresh root
  `Cargo.lock` generated offline first (`cargo generate-lockfile
  --offline`, exit 0, 298 packages). The excluded standalone crate
  `core/tests` was checked separately:
  `cargo check --manifest-path core/tests/Cargo.toml --offline`,
  **exit 0**, 9.91s. Full logs: `~/workspace/mews2/repo-cargo-check.log`,
  `repo-cargo-check-coretests.log`, `repo-lockfile.log` (outside the
  repo; `*.log` is gitignored).
- `trunk build` in `ui/app` (Trunk 0.21.14, prebuilt binary, no
  install needed): **FIXED Dec 5, 2026, exit 0** — `dist/` produced
  (index.html, JS glue, 30 MB wasm, CSS, 29 MB total, dev profile).
  The first run FAILED at the wasm-bindgen step, exit 1
  (`the name 'main' is exported by multiple crates in this build`):
  the shell crate's `#[wasm_bindgen(start)] pub fn main()` and the
  chat crate's `#[wasm_bindgen(start)] pub fn start()` both collided
  with the app's own start (three start functions, not two — the
  assembly report named only the shell one). Fix: both demo entry
  points are now gated behind a `standalone-demo` feature (default
  off) in `ui-core/shell` and `ui-core/chat`, in the build tree and
  the repo copy alike; the standalone demos still build with
  `trunk build --features standalone-demo`. All four cargo checks
  pass (each crate default and with the feature, wasm32 target).
  The dist-output `nvapi-`/`NVIDIA_API_KEY` grep now runs: **zero
  hits in dist/**. Full logs: `~/workspace/mews2/repo-trunk-build.log`
  (failing run), `repo-trunk-build-fixed.log` (passing run). NOTE: the
  wasm is a dev build (30 MB); the Vercel build should use
  `trunk build --release`. NOTE: an earlier trunk attempt was killed
  by a runtime restart before producing output and `/tmp` was wiped
  with it; the binary was re-downloaded and the build re-run cleanly,
  so the exit 1 was a fresh, reproducible result, not restart fallout.
- `data/migrations/010_approvals.sql` (decision d15, edited directly
  by Freddy's orchestrator after assembly): CONFIRMED present in the
  final repo copy — `voice_snippet_url`, `grant_scope` (CHECK
  `one_time`/`standing`), `scope_text`, `granted_for`, `revoked_at`,
  all nullable, plus partial index `approvals_standing_idx` for live
  standing grants. RLS + `REVOKE ALL` + 4 owner-only policies intact
  (lines 38-48). Documented in `data/migrations/README.md`. The
  assembly did not re-copy `data/` after the edit.
- Live checks NOT done and NOT claimed: Trunk build to `dist/` is done
  (see above) but it has not been verified on a phone, no Supabase
  project, no live LLM call, no Vercel deploy. Those need Freddy's
  word, his key, and the deploy step.
