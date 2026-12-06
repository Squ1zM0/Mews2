# Mews2 app shell and bottom navbar (micro-builder E1)

Leptos CSR components for the Mews2 app shell, cloned from the Muse iOS
chat screen, capture c1 (`~/workspace/mews2/ui-captures/2026-12-05-ios-muse-chat-with-bottom-navbar.jpg`,
Dec 5 2026, Muse v18.3.0, iPhone 17 Pro).

## What it builds

- **App shell** (`src/shell.rs`): full-height flex column, scrollable content
  area above the bottom navbar. Owns the active tab signal; Chat is the
  default tab.
- **Bottom navbar** (`src/navbar.rs`): dark pill bar with five icons only,
  no labels, in fixed order Chat, Feed, Ideas, Goals, Library. Chat is
  first and selected, with a lighter dark pill behind its icon. Chat cannot
  be moved or removed. Tab names live on `aria-label`, never as visible text.
- **Icons** (`src/icons.rs`): inline SVG, `currentColor`, 24x24 viewBox.
  Chat is a rounded speech bubble, Feed a newspaper, Ideas a lightbulb,
  Goals a check in a square, Library four shapes.
- **Theme** (`index.html`): dark, near-black background (`#000000`), dark
  grey surfaces (`#1c1c1e`), selected pill (`#3a3a3c`), white text, matching
  capture c1. Safe-area inset is respected at the bottom of the navbar.

## Sources

- `~/workspace/mews2/MASTER.xml`, sections `architecture` and `ui_capture`
- `~/workspace/mews2/UI-SHAPE.xml`, capture c1 and the iOS surface rules
  (default tabs Chat, Feed, Ideas, Goals, Library; bottom bar on mobile;
  max five tabs; Chat first and cannot be moved or removed)

## Build and verify

```sh
cargo check --target wasm32-unknown-unknown > cargo-check.log 2>&1; echo $?
trunk build   # serves dist/ as a static site
```

The crate is `cdylib` + `rlib` so Trunk can build it to WASM and `cargo
check` can type-check it on the host. Rust only, no React, no JavaScript
framework. No real accounts, keys, or live data are touched.
