# Mews2 Settings, batch two (captures c13-c22)

Self-contained Leptos CSR components for the ten Settings sub-screens in
captures c13-c22 (Muse v18.3.0, iPhone 17 Pro, Dec 5, 2026). Micro-builder
F2. The crate carries its own small pill, toggle, and row components in
`src/components.rs`, because the shared component set from the S5 UI core
agent may not exist yet.

## Screens

| Screen | Capture | Theme | Notes |
| --- | --- | --- | --- |
| Redeem invite code | c13 | light | Blue gift box, "Referral code already redeemed", no input, no button |
| Alarms | c14 | light | Empty state only |
| App lock | c15 | light | Require Face ID toggle OFF |
| Voice and avatar | c16 | light | Voice Firm Stamp, Live avatar ON, Background calling ON |
| Voice list | c17 | light | Search, Gender/Accent/Tone pills, 10 voices, Firm Stamp selected |
| Browser | c18 | light | Cookies section, "Clear cloud browser cookies" in red |
| Appearance | c19 | light | Phone mockup, theme circles, Size Extra large, Background System, Mode System checked |
| Messaging channels | c20 | dark | WhatsApp only |
| Notifications | c21 | dark | Allow notifications ON |
| Permissions | c22 | dark | Both defaults "Ask for some actions", counts 18/28/8/6/0, Reset in red |

## Fidelity notes

- Voice list search filters by name or traits; tapping a row moves the
  checkmark. Filter pills toggle an active state.
- Bubbly Pompom is the last voice row and its trait line is cut off at the
  bottom edge of capture c17; only "Feminine, Finnish, Bubbly" is legible,
  so the row carries exactly that. See `src/data.rs`.
- The Permissions screen's top section label is cut off at the top edge of
  capture c22; the master doc records it as "Connector defaults" and the
  screen uses that.
- The gift box on the Redeem screen is drawn with CSS divs, not an image.
  The WhatsApp mark is a green rounded square with a white phone glyph.

## Build

```sh
cargo check --target wasm32-unknown-unknown
trunk serve   # serves the screen switcher with all ten screens
```

The root component `SettingsB` renders a small screen switcher above the
selected screen. The switcher is scaffolding for verification, not part of
the Muse UI being cloned. Each screen is also exported on its own
(`RedeemScreen`, `AlarmsScreen`, and so on) for use by the app shell.
