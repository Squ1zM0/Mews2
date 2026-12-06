//! Mews2 Settings sub-screens, batch two (captures c13-c22).
//!
//! Self-contained Leptos CSR components. No imports from the shared UI core
//! component set: this crate carries its own small pill, toggle, and row
//! components in `components`, so it builds and checks on its own.
//!
//! Screens, in capture order:
//! c13 Redeem invite code, c14 Alarms, c15 App lock, c16 Voice and avatar,
//! c17 Voice list, c18 Browser, c19 Appearance, c20 Messaging channels,
//! c21 Notifications, c22 Permissions.

pub mod components;
pub mod data;
pub mod screens;

use components::SETTINGS_B_CSS;
use leptos::prelude::*;
use screens::*;

/// The ten screens in this batch, in capture order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsBScreen {
    Redeem,
    Alarms,
    AppLock,
    VoiceAvatar,
    VoiceList,
    Browser,
    Appearance,
    MessagingChannels,
    Notifications,
    Permissions,
}

impl SettingsBScreen {
    pub fn all() -> &'static [SettingsBScreen] {
        &[
            SettingsBScreen::Redeem,
            SettingsBScreen::Alarms,
            SettingsBScreen::AppLock,
            SettingsBScreen::VoiceAvatar,
            SettingsBScreen::VoiceList,
            SettingsBScreen::Browser,
            SettingsBScreen::Appearance,
            SettingsBScreen::MessagingChannels,
            SettingsBScreen::Notifications,
            SettingsBScreen::Permissions,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            SettingsBScreen::Redeem => "Redeem",
            SettingsBScreen::Alarms => "Alarms",
            SettingsBScreen::AppLock => "App lock",
            SettingsBScreen::VoiceAvatar => "Voice & avatar",
            SettingsBScreen::VoiceList => "Voice list",
            SettingsBScreen::Browser => "Browser",
            SettingsBScreen::Appearance => "Appearance",
            SettingsBScreen::MessagingChannels => "Messaging channels",
            SettingsBScreen::Notifications => "Notifications",
            SettingsBScreen::Permissions => "Permissions",
        }
    }

    pub fn capture(&self) -> &'static str {
        match self {
            SettingsBScreen::Redeem => "c13",
            SettingsBScreen::Alarms => "c14",
            SettingsBScreen::AppLock => "c15",
            SettingsBScreen::VoiceAvatar => "c16",
            SettingsBScreen::VoiceList => "c17",
            SettingsBScreen::Browser => "c18",
            SettingsBScreen::Appearance => "c19",
            SettingsBScreen::MessagingChannels => "c20",
            SettingsBScreen::Notifications => "c21",
            SettingsBScreen::Permissions => "c22",
        }
    }
}

/// Root component: renders the crate stylesheet once and a small screen
/// switcher above the selected screen, so every screen can be checked in
/// one Trunk run. The switcher is scaffolding for verification, not part of
/// the Muse UI being cloned.
#[component]
pub fn SettingsB() -> impl IntoView {
    let (screen, set_screen) = signal(SettingsBScreen::Redeem);
    view! {
        <style>{SETTINGS_B_CSS}</style>
        <nav class="sb-nav" aria-label="Settings batch two screens">
            <For each=move || SettingsBScreen::all().to_vec() key=|s| s.label() let:choice>
                <button
                    class:active=move || screen.get() == choice
                    on:click=move |_| set_screen.set(choice)
                >
                    {format!("{} {}", choice.capture(), choice.label())}
                </button>
            </For>
        </nav>
        {move || match screen.get() {
            SettingsBScreen::Redeem => view! { <RedeemScreen /> }.into_any(),
            SettingsBScreen::Alarms => view! { <AlarmsScreen /> }.into_any(),
            SettingsBScreen::AppLock => view! { <AppLockScreen /> }.into_any(),
            SettingsBScreen::VoiceAvatar => view! { <VoiceAvatarScreen /> }.into_any(),
            SettingsBScreen::VoiceList => view! { <VoiceListScreen /> }.into_any(),
            SettingsBScreen::Browser => view! { <BrowserScreen /> }.into_any(),
            SettingsBScreen::Appearance => view! { <AppearanceScreen /> }.into_any(),
            SettingsBScreen::MessagingChannels => view! { <MessagingChannelsScreen /> }.into_any(),
            SettingsBScreen::Notifications => view! { <NotificationsScreen /> }.into_any(),
            SettingsBScreen::Permissions => view! { <PermissionsScreen /> }.into_any(),
        }}
    }
}
