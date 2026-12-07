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
/// Fix pass 13, #14: Log out opens a confirmation dialog; confirming
/// shows a local signed-out state with a Sign in button that restores
/// it. Frame-only state machine: the real session clear is backend
/// work — nothing here signs the user out server-side.
#[component]
pub fn SettingsBottom(#[prop(optional)] on_navigate: Option<Callback<&'static str>>) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let (confirm_open, set_confirm_open) = signal(false);
    let (signed_out, set_signed_out) = signal(false);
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
            {move || if signed_out.get() {
                view! {
                    <Card>
                        <p class="card-body">"You are signed out (local preview — the real session is cleared server-side)."</p>
                        <button
                            class="link-blue"
                            on:click=move |_| set_signed_out.set(false)
                        >
                            "Sign in"
                        </button>
                    </Card>
                }.into_any()
            } else {
                view! {
                    <Card>
                        <button
                            class="logout-row"
                            on:click=move |_| set_confirm_open.set(true)
                        >"Log out"</button>
                    </Card>
                }.into_any()
            }}
            {move || confirm_open.get().then(|| view! {
                <div
                    class="dialog-overlay"
                    on:click=move |_| set_confirm_open.set(false)
                >
                    <div
                        class="dialog-card"
                        role="dialog"
                        aria-label="Log out?"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <h2 class="dialog-heading">"Log out of Mews2?"</h2>
                        <p class="card-body">"You will need to sign in again to use Mews2."</p>
                        <div class="dialog-buttons">
                            <PillButton label="Cancel" kind="grey" on_click=Callback::new(move |_| set_confirm_open.set(false)) />
                            <PillButton
                                label="Log out"
                                kind="grey"
                                on_click=Callback::new(move |_| {
                                    set_confirm_open.set(false);
                                    set_signed_out.set(true);
                                })
                            />
                        </div>
                    </div>
                </div>
            })}
            <p class="version-footer">"Mews2 0.1.0"</p>
        </>
    }
}
