//! Mews2 assembled UI app.
//!
//! The app shell (mews2-shell) is the root: its bottom navbar and layout
//! classes frame every screen. The app owns the active tab signal and
//! switches the content area per tab, because `AppShell` keeps its own tab
//! signal internal and does not expose it, so it cannot drive tab switching
//! for a caller. `AppShell` itself is left untouched as the standalone demo
//! shell; this crate reuses its `BottomNavbar`, `Tab`, and CSS classes.
//! A future small change to shell.rs could expose the signal and let
//! `AppShell` be the root directly; that is follow-up work, not done here,
//! because the integration brief forbids rewriting the original crates.
//!
//! Screens mounted, all from the Dec 5, 2026 micro-builders:
//! - Chat tab: approval card (c47 request, pending) above the chat view.
//! - Feed tab: FeedScreen. Ideas tab: IdeasTab. Goals tab: GoalsTab.
//!   Library tab: LibraryTab.
//! - Status screen (tap-avatar destination, c40-c44) and Settings (all
//!   three batches) are not bottom tabs in Muse, so this assembly exposes
//!   them through a small scaffolding nav row at the top of the content
//!   area. That row is assembly scaffolding, not part of the Muse UI being
//!   cloned, same precedent as the screen switcher in `SettingsB`. The
//!   real triggers (avatar tap, settings gear tap) need navigation
//!   callbacks the screen crates do not expose yet; wiring them is
//!   follow-up work, not a rewrite of the screen crates.

use leptos::prelude::*;
use mews2_approval_card::{share::share_space_request, ApprovalCard, NeedsApprovalLink};
use mews2_chat_ui::ChatView;
use mews2_feed_panel::FeedScreen;
use mews2_settings_a::SettingsBatchOne;
use mews2_settings_b::SettingsB;
use mews2_shared::StatusScreen;
use mews2_shell::{BottomNavbar, Tab};
use mews2_tabs::{GoalsTab, IdeasTab, LibraryTab};
use settings_c::{
    connectors::ConnectorsScreen, credentials::SecureCredentialsStore,
    devices::DevicesScreen, settings_top::SettingsTopDark, upgrade::UpgradeScreen,
    wallet::WalletScreen,
};
use wasm_bindgen::prelude::*;

/// Entry point for the Trunk CSR build.
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(Mews2App);
}

/// Every screen the assembled app can show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Chat,
    Feed,
    Ideas,
    Goals,
    Library,
    Status,
    Settings,
}

impl From<Tab> for Screen {
    fn from(tab: Tab) -> Self {
        match tab {
            Tab::Chat => Screen::Chat,
            Tab::Feed => Screen::Feed,
            Tab::Ideas => Screen::Ideas,
            Tab::Goals => Screen::Goals,
            Tab::Library => Screen::Library,
        }
    }
}

/// Which Settings batch the Settings screen shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsSection {
    /// Batch one, captures c3-c12.
    Main,
    /// Batch two, captures c13-c22, with its own screen switcher.
    SubScreens,
    /// Batch three, captures c23-c28.
    WalletMore,
}

/// Which batch-three screen the Settings screen shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsCScreen {
    Connectors,
    Credentials,
    Devices,
    SettingsTop,
    Upgrade,
    Wallet,
}

/// The assembled app: shell layout, bottom navbar, switchable content.
#[component]
pub fn Mews2App() -> impl IntoView {
    let active = RwSignal::new(Tab::Chat);
    let screen = RwSignal::new(Screen::Chat);
    let settings_section = RwSignal::new(SettingsSection::Main);
    let settings_c_screen = RwSignal::new(SettingsCScreen::Connectors);
    let on_select = Callback::new(move |tab: Tab| {
        active.set(tab);
        screen.set(Screen::from(tab));
    });
    // X on the status screen returns to the chat tab.
    let close_status = Callback::new(move |_| {
        active.set(Tab::Chat);
        screen.set(Screen::Chat);
    });

    view! {
        <div class="mews2-shell">
            <main class="mews2-content">
                <nav class="mews2-assembly-nav" aria-label="Assembly scaffolding">
                    <span>"Assembly: "</span>
                    <button on:click=move |_| screen.set(Screen::Status)>"Status"</button>
                    <button on:click=move |_| screen.set(Screen::Settings)>"Settings"</button>
                </nav>
                {move || match screen.get() {
                    Screen::Chat => view! {
                        <NeedsApprovalLink />
                        <ApprovalCard request=share_space_request(
                            "Two Story House Framing Model",
                            "two-story-house-framing-model",
                        ) />
                        <ChatView />
                    }
                    .into_any(),
                    Screen::Feed => view! { <FeedScreen /> }.into_any(),
                    Screen::Ideas => view! { <IdeasTab /> }.into_any(),
                    Screen::Goals => view! { <GoalsTab /> }.into_any(),
                    Screen::Library => view! { <LibraryTab /> }.into_any(),
                    Screen::Status => view! { <StatusScreen on_close=close_status /> }.into_any(),
                    Screen::Settings => view! {
                        <nav class="mews2-assembly-nav" aria-label="Settings batches">
                            <button
                                class:active=move || settings_section.get() == SettingsSection::Main
                                on:click=move |_| settings_section.set(SettingsSection::Main)
                            >"Main"</button>
                            <button
                                class:active=move || settings_section.get() == SettingsSection::SubScreens
                                on:click=move |_| settings_section.set(SettingsSection::SubScreens)
                            >"Sub-screens"</button>
                            <button
                                class:active=move || settings_section.get() == SettingsSection::WalletMore
                                on:click=move |_| settings_section.set(SettingsSection::WalletMore)
                            >"Wallet and more"</button>
                        </nav>
                        {move || match settings_section.get() {
                            SettingsSection::Main => view! { <SettingsBatchOne /> }.into_any(),
                            SettingsSection::SubScreens => view! { <SettingsB /> }.into_any(),
                            SettingsSection::WalletMore => view! {
                                <nav class="mews2-assembly-nav" aria-label="Settings batch three screens">
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Connectors
                                        on:click=move |_| settings_c_screen.set(SettingsCScreen::Connectors)
                                    >"Connectors"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Credentials
                                        on:click=move |_| settings_c_screen.set(SettingsCScreen::Credentials)
                                    >"Credentials"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Devices
                                        on:click=move |_| settings_c_screen.set(SettingsCScreen::Devices)
                                    >"Devices"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::SettingsTop
                                        on:click=move |_| settings_c_screen.set(SettingsCScreen::SettingsTop)
                                    >"Settings top"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Upgrade
                                        on:click=move |_| settings_c_screen.set(SettingsCScreen::Upgrade)
                                    >"Upgrade"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Wallet
                                        on:click=move |_| settings_c_screen.set(SettingsCScreen::Wallet)
                                    >"Wallet"</button>
                                </nav>
                                {move || match settings_c_screen.get() {
                                    SettingsCScreen::Connectors => view! { <ConnectorsScreen /> }.into_any(),
                                    SettingsCScreen::Credentials => view! { <SecureCredentialsStore /> }.into_any(),
                                    SettingsCScreen::Devices => view! { <DevicesScreen /> }.into_any(),
                                    SettingsCScreen::SettingsTop => view! { <SettingsTopDark /> }.into_any(),
                                    SettingsCScreen::Upgrade => view! { <UpgradeScreen /> }.into_any(),
                                    SettingsCScreen::Wallet => view! { <WalletScreen /> }.into_any(),
                                }}
                            }
                            .into_any(),
                        }}
                    }
                    .into_any(),
                }}
            </main>
            <BottomNavbar active=active.read_only() on_select=on_select />
        </div>
    }
}
