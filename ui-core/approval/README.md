# Approval card (micro-builder E3)

Leptos CSR component cloned from Muse iOS capture **c47**
(`~/workspace/mews2/ui-captures/2026-12-05-ios-approval-card-share-space.jpg`,
live Dec 5, 2026, Muse v18.3.0, iPhone 17 Pro, dark mode).

Spec: `~/workspace/mews2/MASTER.xml`, section `ui_capture`, item
"Approval card". Full capture note in `~/workspace/mews2/UI-SHAPE.xml`,
capture c47.

## What the capture shows

- Blue **"Needs approval"** link under the Cobalt avatar and name in the
  chat header while a request is pending.
- The card, a dark card in the chat flow: share icon top left, heading
  `Allow Cobalt to share the space "Two Story House Framing Model"?`,
  body warning that the space may include personal information,
  information from chats, and photos or videos shared, a grey detail box
  with **Space** `two-story-house-framing-model` and **Visibility**
  `Anyone with the link can view unless you restrict access in sharing
  settings.`, then a full-width blue pill **Allow** and below it a dark
  grey pill **Deny**.
- The approval is the explicit-permission gate: nothing consequential
  happens until the user says yes. A decision is terminal for that
  request and is recorded with outcome and age (see c41, approvals
  history).

## Files

| File | What it is |
| --- | --- |
| `Cargo.toml` | Crate `mews2-approval-card`, leptos 0.8 CSR, wasm-bindgen |
| `Trunk.toml` | Trunk build config, `index.html` target |
| `index.html` | Trunk entry, mounts into `#approval-demo` |
| `style.css` | Dark-theme styles read off the capture |
| `src/lib.rs` | `ApprovalCard`, `NeedsApprovalLink`, `ShareIcon`, `ApprovalRequest`, `ApprovalDetail`, `ApprovalDecision` |
| `src/share.rs` | The c47 request verbatim, plus `share_space_request` for any space |
| `src/main.rs` | Demo host: header fragment + c47 card, for `trunk serve` |

## API

```rust
use mews2_approval_card::{ApprovalCard, ApprovalDecision, NeedsApprovalLink};
use mews2_approval_card::share::two_story_house_share_request;

// In a chat view, while a request is pending:
view! {
    <NeedsApprovalLink on_click=move |_| { /* focus the card */ } />
    <ApprovalCard
        request=two_story_house_share_request()
        on_decide=Callback::new(|d: ApprovalDecision| {
            // Record the decision, then perform or abandon the action.
            // Allow fires exactly once; Deny fires exactly once.
        })
    />
}
```

`ApprovalCard` is generic: any request can be built with
`ApprovalRequest::new(heading, body).with_details(vec![...])`. The card
never invents wording; heading, body, and detail rows come from the
request, so the user always sees exactly what they are authorizing.

## Verification

`cargo check --target wasm32-unknown-unknown`, output captured to
`check.log` in this directory. **Passed Dec 5, 2026: exit=0, 0 warnings,
0 errors** (`Finished 'dev' profile [unoptimized + debuginfo] target(s)
in 2.49s`, re-run against the warm cache; the first full build finished
in 4m 42s). The crate type-checks for the wasm target Trunk builds.
Preview with `trunk serve`.

Environment note: the system rustup toolchain on this VM is a partial
install (cargo works, rustc is missing, `rustup toolchain install` fails
on a corrupted download cache, network runs ~65KB/s per connection), so
verification used a standalone rustc 1.100.1 assembled from the official
rustup dist tarballs at `~/.rust-standalone/rustc/` (rustc component
plus host and wasm32-unknown-unknown rust-std, checksums verified), with
`RUSTC` pointed at it and the working cargo from the broken toolchain.
Nothing about the crate depends on that workaround; any working Rust
1.100.1 with the wasm32 target checks it the same way.

## Notes

- Rust only, no React, no JS framework. No network calls, no real
  account, no live data; the demo uses the captured c47 request only.
- This directory is self-contained so it compiles standalone. When the
  S5 UI core crate lands, this component can be moved under it as a
  module without changes to its props.
