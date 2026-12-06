# Mews2 chat UI and composer

Leptos CSR components cloned from Muse iOS capture c1
(`~/workspace/mews2/ui-captures/2026-12-05-ios-muse-chat-with-bottom-navbar.jpg`,
MASTER.xml `ui_capture`, Muse v18.3.0, iPhone 17 Pro).

## What is cloned from c1

- Header: hamburger in a dark circle at left, Cobalt avatar centered with
  the name in a pill below it, phone icon plus three dots in a pill at right.
- Assistant messages: dark grey rounded bubbles, white text, large radius.
- Options widget: dashed rounded rectangle buttons, white text, stacked
  under the message that offered them.
- Composer: dark pill, plus icon left, microphone right, placeholder naming
  the chat and truncated with an ellipsis.
- Demo messages are the verbatim text visible in c1.

## What is not from a capture

- `UserBubble`: no user message is visible in c1. It is styled from the
  dark theme, right aligned, so ownership stays visible. Recheck against a
  capture with a user message before calling it done.
- Exact pixel values: the source docs do not give button size, color,
  spacing, or type. Sizes in `style.css` are the closest approximation
  from the capture. Phase 1 is a clone; the clean rebuild is Phase 3 only.

## Components

`ChatHeader`, `AssistantBubble`, `UserBubble`, `OptionsWidget`,
`Composer`, `ChatView` (the full screen, mounted by `start()`).

## Build

```sh
cargo check
trunk build
trunk serve
```

`cargo check` runs on the host target; the crate builds to `cdylib` for
Trunk and `rlib` for host checks.

## Verification (Dec 5, 2026)

`cargo check --offline` PASSED, exit 0, finished in 2m 43s on the final
incremental run. Full output in `cargo-check.log`: leptos_macro,
leptos_dom, leptos_server, and leptos 0.7.8 all checked, then
`Checking mews2-chat-ui v0.1.0`, then `Finished dev profile`. One
warning only, from a dependency: proc-macro-error2 v2.0.1 code that a
future Rust will reject; not this crate's code. No errors, no warnings
from this crate.

## Environment note (Dec 5, 2026)

The Rust toolchain on this machine was corrupted when this crate was
written: `~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu` had no
binaries and rustup reinstalls failed on truncated downloads
(`could not rename ... .partial`, bad checksum, ~100 KB/s to
static.rust-lang.org). The toolchain was repaired by downloading the
rustc, cargo, and rust-std 1.100.1 component tarballs directly with curl
(resume enabled) into `../.rust-dl/` and installing them to a local
prefix. If `cargo` is missing again, that is the first place to look.
