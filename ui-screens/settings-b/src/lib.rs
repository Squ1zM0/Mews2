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
pub fn SettingsB(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    /// Which screen to mount on; defaults to Redeem. The app passes the
    /// screen a Main row asked for, so rows land on their screen (F33).
    #[prop(optional)] initial_screen: Option<SettingsBScreen>,
) -> impl IntoView {
    // The switcher mounts on `initial_screen` (Redeem by default) on
    // every remount: nothing persists a previous screen (F41).
    // Fix pass 13, #15: the Voice row navigates with key "voicelist".
    // The app's navigate_settings has no "voicelist" arm (unknown keys
    // land on Main), so this router intercepts it here and switches to
    // the Voice list locally; every other key forwards to the app.
    // App wiring still owed (one line in ui/app/src/lib.rs
    // navigate_settings): `"voicelist" => { settings_section.set(
    // SettingsSection::SubScreens); settings_b_screen.set(
    // SettingsBScreen::VoiceList); }` — needed only if the app ever
    // routes "voicelist" from outside this crate.
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let (screen, set_screen) = signal(initial_screen.unwrap_or(SettingsBScreen::Redeem));
    let local_nav = Callback::new(move |key: &'static str| {
        if key == "voicelist" {
            set_screen.set(SettingsBScreen::VoiceList);
        } else {
            nav.run(key);
        }
    });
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
            SettingsBScreen::Redeem => view! { <RedeemScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::Alarms => view! { <AlarmsScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::AppLock => view! { <AppLockScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::VoiceAvatar => view! { <VoiceAvatarScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::VoiceList => view! { <VoiceListScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::Browser => view! { <BrowserScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::Appearance => view! { <AppearanceScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::MessagingChannels => view! { <MessagingChannelsScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::Notifications => view! { <NotificationsScreen on_navigate=local_nav on_close=close /> }.into_any(),
            SettingsBScreen::Permissions => view! { <PermissionsScreen on_navigate=local_nav on_close=close /> }.into_any(),
        }}
    }
}
