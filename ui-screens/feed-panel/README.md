# Mews2 Feed, Side Panel, Long-Press (F5)

Leptos CSR components for the Mews2 Feed screen, Feed instructions editor,
side panel, and long-press menu. Self-contained: this crate defines its own
small components, since the shared component set from the S5 UI core agent
may not exist yet. When that set lands, swap the local components in
`src/components.rs` for the shared ones, keeping the same props and the
same rendered shape.

## Source of truth

Live Muse iOS captures, Muse v18.3.0 on iPhone 17 Pro, Dec 5 2026:

| Screen | Capture | What it shows |
| --- | --- | --- |
| Feed main | c36 `2026-12-05-ios-feed-main.jpg` | Header, Feed heading, prompt pill, post cards, deadline card, action row |
| Feed instructions | c35 `2026-12-05-ios-feed-instructions.jpg` | Card, explainer, prompt text, Cancel / Save (Save greyed out when unchanged) |
| Side panel | c37-c39 | Cobalt heading, TABS, Connectors, spaces, SIDE CHATS with pins and current chat highlighted |
| Long-press menu | c48-c49 | Reaction tray plus Reply, Copy, Select, Share on assistant messages; Reply, Copy, Select, Delete in red on own messages |

Field-level observations live in `~/workspace/mews2/UI-SHAPE.xml`,
entries c35-c39 and c48-c49. The Feed unit fields are the ones probed live
in probe p15 (`~/workspace/mews2/PROBE-RESULTS.xml`).

## Layout

- `src/data.rs` — sample data taken verbatim from the captures.
- `src/feed.rs` — `FeedScreen`, `FeedPromptPill`, `FeedPostCard`,
  `DeadlineCard`.
- `src/feed_instructions.rs` — `FeedInstructionsEditor`. Save is disabled
  while the draft equals the saved prompt, exactly as in the capture.
- `src/side_panel.rs` — `SidePanel` with TABS, Connectors, spaces (no
  SPACES heading is visible in the capture, so none is rendered), SIDE
  CHATS, and the bottom bar (settings gear, Search pill, compose icon).
- `src/long_press.rs` — `LongPressMenu` and `ReactionTray`. Rows differ by
  message ownership: assistant messages get Share, own messages get Delete
  in red. That difference is live-observed, not assumed.
- `src/components.rs` — small local components (Pill, PanelRow,
  SectionHeading, CircleButton) plus the dark theme tokens from the
  captures.
- `src/main.rs` — binary mount point for the Trunk build.

## Build

```sh
cargo check --target wasm32-unknown-unknown > /tmp/f5-cargo-check.log 2>&1; echo $?
trunk serve
```

Live data replaces the sample data in `src/data.rs` later, through the API
routes in `build/api/`. Nothing in this crate calls a network endpoint and
nothing touches a real account.
