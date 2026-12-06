# Mews2 Settings, batch one (captures c3-c12)

Leptos CSR components for the Muse iOS Settings screens captured Dec 5, 2026
(Muse v18.3.0, iPhone 17 Pro). Light mode sheet, matching the captures.

## Screens built

| Screen | Capture | Component |
| --- | --- | --- |
| Settings top, Free plan 100% used, Additional tokens 41% / 4.1B left | c3 | `SettingsTop` |
| Settings middle rows (Notifications through Legal info) | c4 | `SettingsMid` |
| Settings bottom, Meta Account, Log out in red, Muse v18.3.0 | c5 | `SettingsBottom` |
| Help & support, Shake phone toggle on | c6 | `HelpSupport` |
| Legal info, Muse and Meta policy links | c7 | `LegalInfo` |
| Report an issue, logs and diagnostics | c8 | `ReportIssue` |
| Data controls, Help improve toggle on, Reset Cobalt in red | c9 | `DataControls` |
| Archived chats, 12 titles | c10 | `ArchivedChats` |
| Import memory, paste field, Add memory | c11 | `ImportMemory` |
| Download your agent data dialog | c12 | `DownloadDataDialog` |

## Shared components (self-contained)

This batch defines its own small `Sheet`, `BackHeader`, `Card`,
`SettingsRow`, `ExternalRow`, `ToggleRow`, `PillButton`, `ProgressBar`,
and `SectionLabel` components in `src/components.rs`, because the shared
UI-core component set may not exist yet. When UI-core lands, these screens
should be re-pointed at the shared components and this local set removed.

## Notes from the captures

- Browser, Voice & avatar, App lock, and Alarms appear on iOS in v18.3.0
  even though the docs said they were Android-only. Live wins; they are
  included in the middle and bottom screens.
- Reset is named after the agent, "Reset Cobalt", not just "Reset".
- Archived chat titles truncate with an ellipsis exactly as captured.
- Toggles are interactive (local signal) but display-only: nothing is
  persisted. Wiring them to real settings is a later step.

## Build

```sh
cargo check --target wasm32-unknown-unknown
trunk serve
```

Requires the Rust toolchain with the `wasm32-unknown-unknown` target.

## Verification

`cargo check --target wasm32-unknown-unknown -j 2 --offline` passes,
exit 0, log `cargo-check-10.log`. Leptos resolved to v0.7.8. The only
warning is a pre-existing future-incompatibility note about the
`proc-macro-error2` dependency, not about this crate's code. Two E0308
type errors found by the first full check (optional props passed as
`Some(...)` instead of bare values) were fixed in `settings_top.rs` and
`report_data.rs` and the re-check passed.

Note on the environment: the VM's rustup toolchain was broken on arrival
(corrupt partial install), so a standalone toolchain was installed from
the Rust component tarballs into `workspace/mews2/build/toolchain/`
(rustc/cargo 1.100.1 plus the wasm32 target). That toolchain is shared
with the other builders, not part of this batch.
