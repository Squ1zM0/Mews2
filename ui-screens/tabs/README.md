# Mews2 F4: Library, Goals, Ideas tabs

Leptos CSR components cloned from the Muse iOS captures **c29-c34**
(Muse v18.3.0, iPhone 17 Pro, Dec 5, 2026).

Source of truth: `~/workspace/mews2/MASTER.xml` section `ui_capture`,
and `~/workspace/mews2/UI-SHAPE.xml` entries c29-c34. Capture images live in
`~/workspace/mews2/ui-captures/`:

- c29 Library, Files tab: folder pill "System Files", Files/Media toggle
  with Files selected, 3-column thumbnail grid.
- c30 Library, Media tab, empty: Media selected, empty 3-column grid of
  dark placeholder tiles.
- c31 Library, Files tab, loading: Files selected, spinner centered on an
  otherwise empty screen.
- c32 Goals, three-dots filter menu: Show subtitles (checked), Hide
  subtitles, Show first (grey), Tracking (checked), Goals, Completed
  goals (radio).
- c33 Goals, main: heading Goals, green dot + Tracking in green, goal
  rows with an empty checkbox left and three dots right, "Show 6 more",
  "Create a goal" with category rows Health, Relationships, Finance,
  Career, Interests, Productivity, Something else, each with a plus.
- c34 Ideas, main: heading Ideas, cards with an emoji icon, bold title,
  and grey body.

## Components

Public, in `src/lib.rs`:

| Component | Capture | Notes |
| --- | --- | --- |
| `LibraryTab` | c29-c31 | Full tab: toggle switches Files grid, Media empty grid, loading spinner |
| `LibraryFilesTab` | c29 | Files grid only, with the System Files folder pill header |
| `LibraryMediaTab` | c30 | Media empty state only |
| `LibraryLoadingTab` | c31 | Loading spinner state only |
| `GoalsTab` | c32-c33 | Goal rows, Show 6 more, Create a goal, filter menu |
| `GoalsFilterMenu` | c32 | Standalone filter menu (needs the signals passed in) |
| `IdeasTab` | c34 | Idea cards |
| `TabBar` | c29-c34 | Bottom navbar, five icons, active tab pill |
| `TabHeader` | c30-c34 | Hamburger, Cobalt avatar + name, three dots |
| `FilesMediaToggle` | c29-c31 | Files / Media pill toggle |
| `TabsStyles` | - | The stylesheet for every component here |

Data types `LibraryFile`, `Goal`, `Idea` and the `sample_*()` seed
functions carry the exact items visible in the captures.

## Self-contained

Every small component these tabs need lives in this crate, because the
shared component set from the S5 UI core agent may not exist yet. When it
does, the local `TabBar`, `TabHeader`, and `FilesMediaToggle` can be
swapped for the shared ones without changing the tab components' public
API.

Dark theme only, matching the captures. In Muse, Settings follows the
system theme, but c29-c34 are all dark; light mode is out of scope here.

## Verify

```sh
cargo check
cargo check --target wasm32-unknown-unknown   # needs the wasm target installed
```

Build output goes to a file; check the exit code, never pipe through
`tail`. `cargo check` is the verification for this crate: it proves the
Leptos components compile. Visual fidelity against the captures is a
phone check, done by Freddy, not by this crate.
