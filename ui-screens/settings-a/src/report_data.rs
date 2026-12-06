//! Report an issue (c8) and Data controls (c9).

use crate::components::*;
use leptos::prelude::*;

/// Capture c8: Report an issue, logs and diagnostics.
#[component]
pub fn ReportIssue() -> impl IntoView {
    view! {
        <div class="screen">
            <section class="sheet">
                <button class="sheet-close" aria-label="Close">"✕"</button>
                <h1 class="sheet-title">"Report an issue"</h1>
                <h2 class="dialog-heading">
                    "Would you like to include additional logs and diagnostics?"
                </h2>
                <p class="card-body">
                    "Device, account and app information, plus basic operational data, \
                    will be automatically included. Additional logs can include chat \
                    history including messages and their content, app activity, network \
                    information, and crash and device logs. The next screen describes \
                    the problem and adds screenshots or videos. Information chosen \
                    will be sent to Meta for review and may be used to improve Muse."
                </p>
                <PillButton label="Include and Continue" kind="blue" />
                <button class="link-blue block">"Don't Include and Continue"</button>
            </section>
        </div>
    }
}

/// Capture c9: Data controls. Reset is named after the agent, Cobalt.
#[component]
pub fn DataControls() -> impl IntoView {
    view! {
        <div class="screen">
            <BackHeader title="Data controls" />
            <Card>
                <p class="card-title">"Your privacy is important to us"</p>
                <p class="card-body">
                    "Learn about the steps we take to keep your information private and secure. "
                    <button class="link-blue inline">"Learn more"</button>
                </p>
            </Card>
            <Card>
                <ToggleRow
                    label="Help improve our AI models"
                    detail="Allow us to use your interactions with Muse to develop and improve AI at Meta"
                    initial=true
                />
            </Card>
            <Card>
                <SettingsRow icon="" label="Archived chats" />
                <SettingsRow icon="" label="Import memory" />
                <SettingsRow icon="" label="Download your agent data" />
            </Card>
            <Card>
                <button class="reset-row">"Reset Cobalt"</button>
            </Card>
            <p class="danger-note">
                "Permanently deletes your Muse data, including chat history, files and active tasks."
            </p>
        </div>
    }
}
