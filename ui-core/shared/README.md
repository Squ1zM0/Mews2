# Mews2 shared components and status screen (micro-builder E4)

Source: MASTER.xml `ui_capture` (status screen item) and live iOS
captures c40-c44 in `workspace/mews2/ui-captures/` (Muse v18.3.0,
iPhone 17 Pro, dark theme).

## What is built

Shared components (`src/components/`), the set every other UI screen
builds on:

- `Pill` - fully rounded container for buttons, the tab bar, the
  composer, and selected tab segments.
- `Toggle` - iOS-style blue switch (ON in c4/c9/c16, OFF in c15).
- `ListRow` - icon tile left, title, optional subtitle and meta line,
  optional chevron right (c3-c5, c40, c41).
- `Card` - rounded content container (SOUL/MEMORY cards c43,
  approval detail box c47).
- `TabPill` - the five-icon segmented pill: Activity, Approvals,
  Browser tasks, Identity, Email, in that order (c40-c44).

Status screen (`src/status.rs`):

- Common header on all five tabs: X top left, share icon top right,
  Cobalt avatar with pencil edit badge, name "Cobalt", green
  lightning "Connected".
- Activity tab (c40): "6 scheduled tasks" with expand chevron,
  "Today" section, activity rows with title, subtitle, time.
- Approvals tab (c41): "Approvals history", past decisions with
  outcome and age, not only pending approvals.
- Browser tasks tab (c42): "1 browser task", plus button, task row
  with thumbnail, title, domain.
- Identity tab (c43): name, vibe, VIBE label, Edit pill, SOUL card
  (purple gradient, 10.10.26) and MEMORY card (green gradient,
  12.05.26), both "ACCESS WITH CARE".
- Email tab (c44): empty state, "Give your Muse an email address",
  "Cobalt doesn't have an email address yet", blue "Create an email".

Row content is the sample data visible in the captures, kept as
constants (`SAMPLE_ACTIVITY`, `SAMPLE_APPROVALS`,
`SAMPLE_BROWSER_TASKS`) until the API layer wires in live data.

## Build

Rust only, Leptos 0.7 CSR via Trunk. No React, no JS framework.

```sh
cargo check            # host check of lib + preview binary
trunk serve            # serve the status screen preview
```

`src/main.rs` mounts `StatusScreen` for the standalone preview.
`check.log` holds the latest `cargo check` output.
