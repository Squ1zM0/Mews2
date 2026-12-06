# Mews2 UI assembly and Leptos version pin

## The pin: Leptos 0.8

One version for the whole UI: **Leptos 0.8** (resolves to 0.8.23 offline).

### Correction to the brief

The brief counted 0.7 as chat, shared, settings-a, settings-c, and the A1
workspace web crate, and 0.8 as shell, approval, settings-b, feed-panel.
That count is wrong: **`ui-screens/tabs` is Leptos 0.8**, not 0.7. The real
count among the nine assembly crates is 0.8 five (shell, approval,
settings-b, tabs, feed-panel) against 0.7 four (chat, shared, settings-a,
settings-c). The A1 web crate is 0.7, but it is a separate scaffold
workspace holding a placeholder hello app, not an assembly member, so it
does not vote; it is left at 0.7 untouched.

### Why 0.8, not 0.7

- **Majority.** Five of the nine assembly crates already use 0.8.
- **Fewest crates to touch.** Four version bumps (chat, shared,
  settings-a, settings-c) instead of five the other way.
- **The root is already 0.8.** The app shell, which the assembled app is
  built on, was written against 0.8.
- **0.8 is the current stable.** 0.9 exists only as a prerelease
  (0.9.0-rc2), per the note the tabs builder left in its Cargo.toml.
- **The API surface the crates actually use is identical across 0.7 and
  0.8**, verified against the vendored crate sources in the local cargo
  registry, not from memory: `leptos::prelude::*` (contents differ only in
  items no crate uses: `text_prop`, `AnyView` re-export, `ServerFnError`
  variants), `signal()`, `RwSignal::new`, `Callback::new`,
  `mount_to_body` (byte-identical signature in 0.7.8 and 0.8.23),
  `#[component]` / `#[prop(into)]` / `#[prop(optional)]` /
  `#[prop(default = ...)]`, `class=` / `class:`, `on:click`, `<For>` /
  `<Show>`. No crate uses `create_signal`, `create_effect`,
  `create_resource`, `Action`, `ServerFn`, `AnyView`, `TextProp`, or
  `leptos::ev`. `ClassAttribute` exists in the tachys prelude for both
  0.1.9 (Leptos 0.7) and 0.2.19 (Leptos 0.8), so the shell crate's
  explicit import compiles under either version.

### The 0.7 naming rule still holds in 0.8

MASTER.xml records that in Leptos 0.7, `#[component]` on a snake_case
function generates a PascalCase component. The same
`convert_from_snake_case` exists in `leptos_macro` 0.8.20 (component.rs),
verified in the vendored source, so the rule holds under the pin.
Settings-c already follows it for its primitives, and its six screen
functions (`connectors_screen`, `secure_credentials_store`,
`devices_screen`, `settings_top_dark`, `upgrade_screen`,
`wallet_screen`) rely on the conversion; the app crate imports them by
their generated PascalCase names (`ConnectorsScreen`, etc.).

## What changed

Version bumps only, in four Cargo.toml files, no screen, content, or
layout changes anywhere:

- `ui-core/chat/Cargo.toml`: leptos 0.7 to 0.8
- `ui-core/shared/Cargo.toml`: leptos "0.7" to 0.8 with `csr` feature
- `ui-screens/settings-a/Cargo.toml`: leptos 0.7 to 0.8
- `ui-screens/settings-c/Cargo.toml`: leptos 0.7 to 0.8

The five 0.8 crates were not touched. No other file in the original
crates was edited.

## Workspace layout

`build/ui/Cargo.toml` is a virtual workspace whose only member is the new
`app` crate. The nine UI crates are mounted as path dependencies of the
app crate (`app/Cargo.toml`), not as workspace members, because Cargo
requires every workspace member to sit hierarchically below the workspace
root and the crates live in `../ui-core/` and `../ui-screens/`. One
`cargo check` in this directory still compiles all ten crates together
under a single Cargo.lock. The app crate (`build/ui/app/`, package
`mews2-ui-app`) is the root: it owns the active tab signal and mounts
every screen behind the shell layout (`mews2-shell` CSS classes and
`BottomNavbar`).

`AppShell` itself is not the root component, because it keeps its tab
signal internal and renders whatever children it is given without
switching on the tab, so it cannot drive tab switching for a caller. The
assembly reuses its `BottomNavbar`, `Tab`, and CSS classes instead, and
`AppShell` stays untouched as the standalone demo shell. A future small
change to shell.rs exposing the signal would let `AppShell` be the root
directly; that is follow-up work, not done here.

Screens mounted by the app: Chat tab (approval card for the c47 request,
pending, above the chat view, as in the capture), Feed, Ideas, Goals,
Library, Status screen, and Settings (all three batches, with a batch
switcher; batch three has its own six-screen switcher). Status and
Settings are not bottom tabs in Muse, and the screen crates expose no
navigation callbacks for the real triggers (avatar tap, settings gear
tap), so the assembly exposes them through a small nav row at the top of
the content area. That row is assembly scaffolding, not part of the Muse
UI being cloned, same precedent as the screen switcher in `SettingsB`.

`app/style.css` is the member crates' stylesheets concatenated
(shell theme, chat, approval, settings-a); tabs, feed-panel,
settings-b, and settings-c render their own inline styles.

## Verify

Toolchain: Rust 1.100.1 at `~/workspace/mews2/build/toolchain/bin`.
Isolated `CARGO_HOME` at `build/ui/.cargo-home` (registry symlinked to
the shared cache), so this workspace never contends for the shared
package-cache lock.

```sh
export PATH="$HOME/workspace/mews2/build/toolchain/bin:$PATH"
export CARGO_HOME="$HOME/workspace/mews2/build/ui/.cargo-home"
cd ~/workspace/mews2/build/ui
cargo check --offline --target wasm32-unknown-unknown > cargo-check.log 2>&1
echo "EXIT=$?"
```

Build the assembled app to `dist/` with Trunk:

```sh
cd ~/workspace/mews2/build/ui/app
trunk build
```

## Verification result

**PASS, Dec 5, 2026.** `cargo check --offline --target
wasm32-unknown-unknown` in this directory: **exit 0**,
`Finished dev profile`, log `cargo-check.log`. Leptos resolves to
0.8.23 (see `Cargo.lock`). All ten crates compile: the app plus the nine
UI crates, including the four bumped from 0.7, which needed no code
changes at all, only the version strings. The first run failed with
exactly one error, in the new app crate only (an import of
`share_space_request` from the approval crate root instead of its
`share` module); fixed, re-run exit 0. One benign warning remains:
profiles in non-root workspace packages are ignored, so the app
crate's `[profile.release]` has no effect; the check is unaffected.
