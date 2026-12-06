//! Settings top, middle, and bottom (captures c3, c4, c5).
//! Light mode sheet. c3 and c26 are the same content in light and dark;
//! this batch builds the light variant from c3.

use crate::components::*;
use leptos::prelude::*;

/// Capture c3: Settings top, light mode sheet.
#[component]
pub fn SettingsTop() -> impl IntoView {
    view! {
        <Sheet title="Settings">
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
                <button class="link-blue">"Upgrade"</button>
            </Card>
            <Card>
                <SettingsRow icon="▦" label="Connectors" />
                <SettingsRow icon="📱" label="Devices" />
                <SettingsRow icon="👛" label="Wallet" />
                <SettingsRow icon="🔑" label="Secure credentials store" />
                <SettingsRow icon="✋" label="Permissions" />
                <SettingsRow icon="💬" label="Messaging channels" />
                <SettingsRow icon="🔔" label="Notifications" />
            </Card>
        </Sheet>
    }
}

/// Capture c4: Settings middle.
#[component]
pub fn SettingsMid() -> impl IntoView {
    view! {
        <Sheet title="Settings">
            <Card>
                <SettingsRow icon="🔔" label="Notifications" />
                <SettingsRow icon="🖌" label="Appearance" />
                <SettingsRow icon="🌐" label="Browser" />
                <SettingsRow icon="📞" label="Voice & avatar" />
                <SettingsRow icon="🪪" label="App lock" />
                <SettingsRow icon="⏰" label="Alarms" />
            </Card>
            <Card>
                <SettingsRow icon="🎁" label="Redeem referral code" />
            </Card>
            <Card>
                <SettingsRow icon="🔒" label="Data controls" />
                <SettingsRow icon="❗" label="Report an issue" />
                <SettingsRow icon="?" label="Help & support" />
                <SettingsRow icon="🛡" label="Legal info" />
            </Card>
            <SectionLabel text="Your account" />
        </Sheet>
    }
}

/// Capture c5: Settings bottom.
#[component]
pub fn SettingsBottom() -> impl IntoView {
    view! {
        <Sheet title="Settings">
            <Card>
                <SettingsRow icon="🪪" label="App lock" />
                <SettingsRow icon="⏰" label="Alarms" />
                <SettingsRow icon="🎁" label="Redeem referral code" />
                <SettingsRow icon="🔒" label="Data controls" />
                <SettingsRow icon="❗" label="Report an issue" />
                <SettingsRow icon="?" label="Help & support" />
                <SettingsRow icon="🛡" label="Legal info" />
            </Card>
            <SectionLabel text="Your account" />
            <Card>
                <SettingsRow
                    icon="M"
                    label="Meta Account"
                    detail="Password, security, personal details"
                />
            </Card>
            <Card>
                <button class="logout-row">"Log out"</button>
            </Card>
            <p class="version-footer">"Muse v18.3.0"</p>
        </Sheet>
    }
}
