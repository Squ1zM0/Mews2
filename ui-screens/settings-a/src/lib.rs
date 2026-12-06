//! Mews2 Settings screens, batch one (captures c3-c12).
//! Leptos CSR components, self-contained: the shared UI-core component
//! set may not exist yet, so this crate defines its own small pill,
//! toggle, and row components in `components`.

pub mod account;
pub mod archived;
pub mod components;
pub mod help_legal;
pub mod report_data;
pub mod settings_top;

use components::Sheet;
use leptos::prelude::*;
use settings_top::{SettingsBottom, SettingsMid, SettingsTop};

/// The Settings Main list: captures c3, c4 and c5 are the top, middle
/// and bottom of ONE scrolling sheet, so this renders a single sheet
/// with the deduplicated rows (F32). The sub-screens and account
/// screens (help, legal, report, data controls, archived chats, import
/// memory, download dialog) are separate components in this crate that
/// the app renders on navigation; they are NOT rendered inline here,
/// so no row appears twice (F32). Row taps navigate via `on_navigate`
/// (F33) and the sheet X closes via `on_close` (F34); with no callbacks
/// the list is inert, exactly as before, so the crate still checks
/// standalone.
#[component]
pub fn SettingsBatchOne(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    // The stripped optional setters take bare callbacks, so normalise
    // the optional props once here; with no callbacks both are no-ops
    // and the list is inert, as before.
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <main class="settings-batch">
            <Sheet title="Settings" on_close=close>
                <SettingsTop on_navigate=nav />
                <SettingsMid on_navigate=nav />
                <SettingsBottom on_navigate=nav />
            </Sheet>
        </main>
    }
}
