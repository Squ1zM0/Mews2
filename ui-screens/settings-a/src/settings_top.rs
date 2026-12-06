//! Settings Main list sections (captures c3, c4, c5).
//! c3, c4 and c5 are the top, middle and bottom of ONE scrolling Main
//! sheet, so the three sections below render inside a single sheet
//! (see `SettingsBatchOne`) with the rows deduplicated (F32):
//! Notifications appears once, App lock / Alarms / Redeem / Data
//! controls / Report / Help / Legal appear once. Dark mode sheet (F37).
//! Rows navigate via `on_navigate` (F33) to their screens, including
//! Browser, App lock and Redeem (keys "browser", "applock", "redeem").

use crate::components::*;
use leptos::prelude::*;

/// Capture c3 (top of Main): plan cards and the first rows card.
#[component]
pub fn SettingsTop(#[prop(optional)] on_navigate: Option<Callback<&'static str>>) -> impl IntoView {
    // `on_navigate` is Option; the stripped optional setters on
    // SettingsRow take the bare callback, so normalise once here.
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <>
            <Card>
                <div class="plan-block">
                    <div class="plan-head">
                        <span class="plan-name">"Free plan"</span>
                        <span class="plan-used">"100% used"</span>
                    </div>
                    <p class="plan-note">"Weekly limit resets on Dec 6"</p>
                    <ProgressBar percent=100 />
                </div>
                <div class="plan-block">
                    <div class="plan-head">
                        <span class="plan-name">"Additional tokens"</span>
                        <span class="plan-used">"41% used"</span>
                    </div>
                    <p class="plan-note">"4.1B tokens left"</p>
                    <p class="plan-note">"Never expires"</p>
                    <ProgressBar percent=41 />
                </div>
                <button
                    class="link-blue"
                    on:click=move |_| nav.run("upgrade")
                >
                    "Upgrade"
                </button>
            </Card>
            <Card>
                <SettingsRow icon="connectors" label="Connectors" destination="connectors" on_navigate=nav />
                <SettingsRow icon="devices" label="Devices" destination="devices" on_navigate=nav />
                <SettingsRow icon="wallet" label="Wallet" destination="wallet" on_navigate=nav />
                <SettingsRow icon="credentials" label="Secure credentials store" destination="credentials" on_navigate=nav />
                <SettingsRow icon="permissions" label="Permissions" destination="permissions" on_navigate=nav />
                <SettingsRow icon="messaging" label="Messaging channels" destination="messaging" on_navigate=nav />
                <SettingsRow icon="notifications" label="Notifications" destination="notifications" on_navigate=nav />
            </Card>
        </>
    }
}

/// Capture c4 (middle of Main), deduplicated against c3/c5.
#[component]
pub fn SettingsMid(#[prop(optional)] on_navigate: Option<Callback<&'static str>>) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <>
            <Card>
                <SettingsRow icon="appearance" label="Appearance" destination="appearance" on_navigate=nav />
                <SettingsRow icon="browser" label="Browser" destination="browser" on_navigate=nav />
                <SettingsRow icon="voice" label="Voice & avatar" destination="voice" on_navigate=nav />
                <SettingsRow icon="applock" label="App lock" destination="applock" on_navigate=nav />
                <SettingsRow icon="alarms" label="Alarms" destination="alarms" on_navigate=nav />
            </Card>
            <Card>
                <SettingsRow icon="redeem" label="Redeem referral code" destination="redeem" on_navigate=nav />
            </Card>
            <Card>
                <SettingsRow icon="data" label="Data controls" destination="data-controls" on_navigate=nav />
                <SettingsRow icon="report" label="Report an issue" destination="report" on_navigate=nav />
                <SettingsRow icon="help" label="Help & support" destination="help" on_navigate=nav />
                <SettingsRow icon="legal" label="Legal info" destination="about" on_navigate=nav />
            </Card>
            <SectionLabel text="Your account" />
        </>
    }
}

/// Capture c5 (bottom of Main), deduplicated against c3/c4: the
/// account section only. The Mews2 Account row navigates to the
/// account screen via `on_navigate` (key "account", F33).
#[component]
pub fn SettingsBottom(#[prop(optional)] on_navigate: Option<Callback<&'static str>>) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <>
            <Card>
                <SettingsRow
                    icon="M"
                    label="Mews2 Account"
                    detail="Email, display name, agent name"
                    destination="account"
                    on_navigate=nav
                />
            </Card>
            <Card>
                <button class="logout-row">"Log out"</button>
            </Card>
            <p class="version-footer">"Mews2 0.1.0"</p>
        </>
    }
}
