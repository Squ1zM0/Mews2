# Mews2 — Settings batch three (captures c23–c28)

Self-contained Leptos CSR components, built from the live iOS captures
in `~/workspace/mews2/ui-captures/` (Muse v18.3.0, iPhone 17 Pro).

## Screens

| Component | Capture | What it shows |
|---|---|---|
| `secure_credentials_store` | c23 | Secure credentials store, dark. Domain + masked username rows, chevron right, plus button. Masked usernames recorded only as the app shows them, never unmasked. |
| `wallet_screen` | c24 | Wallet, dark. Link and Shop Pay, both Add, no PayPal row (Link + Shop Pay only, probe p8). |
| `devices_screen` | c25 | Devices, dark. iPhone 17 Pro, green dot Active · iOS. Allow community devices toggle OFF with the unverified-community explainer. |
| `settings_top_dark` | c26 | Settings top, dark. Free plan 100% used, weekly limit resets Dec 6, Additional tokens 41% used (4.1B left), Upgrade link, rows Connectors, Devices, Wallet, Secure credentials store, Permissions, Messaging channels, Notifications. |
| `upgrade_screen` | c27 | Upgrade for more Muse. Power/Maximum segmented toggle (Power selected), $20/month, 500M weekly Muse tokens, Runs on Muse Wonder, 20 phone calls per day, terms footer, Continue (blue pill) and Buy more tokens (dark pill). |
| `connectors_screen` | c28 | Connectors list. Search connectors, Available/Connected tabs, Featured (Google Calendar, Finances Plaid, Messenger), full category lists: Productivity 27, Shopping 4, Social 8, Health 5, Business 21, Your Device 7, Custom 7. View = connected, Connect = not connected. Connected tab also shows Browser and Muse Mail. |

## Primitives

`src/components.rs` holds the small local primitives (screen header,
section card, row, icon row, blue/dark pills, toggle, progress bar,
section label, explainer, segmented toggle) because the shared S5 UI
core component set may not exist yet. When it lands, these screens
should be re-pointed at it.

## Build

```sh
cargo check
trunk build --release   # needs trunk + wasm32-unknown-unknown target
```

## Notes

- Static data only; nothing here reads a live account.
- No PayPal anywhere: the wallet is Link + Shop Pay only.
- Settings follows the system theme; c26 is the dark form of c3.
