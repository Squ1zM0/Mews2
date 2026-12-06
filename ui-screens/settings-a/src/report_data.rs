//! Report an issue (c8) and Data controls (c9).

use crate::archived::DownloadDataDialog;
use crate::components::*;
use leptos::prelude::*;

/// Capture c8: Report an issue, logs and diagnostics.
/// The X calls `on_close` when provided (F34); without it the button
/// is inert, as before.
#[component]
pub fn ReportIssue(
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <div class="screen">
            <section class="sheet">
                <button
                    class="sheet-close"
                    aria-label="Close"
                    on:click=move |_| {
                        if let Some(cb) = on_close {
                            cb.run(());
                        }
                    }
                >
                    "✕"
                </button>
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
/// The "Download your agent data" row opens the download dialog (F35);
/// the dialog renders only while triggered and dismisses on Cancel,
/// backdrop click, or Escape.
#[component]
pub fn DataControls(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let (show_download, set_show_download) = signal(false);
    let open_download = Callback::new(move |_| set_show_download.set(true));
    let close_download = Callback::new(move |_| set_show_download.set(false));
    view! {
        <div class="screen">
            <BackHeader title="Data controls" on_navigate=nav />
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
                <SettingsRow icon="archive" label="Archived chats" destination="archived" on_navigate=nav />
                <SettingsRow icon="upload" label="Import memory" destination="memory" on_navigate=nav />
                <SettingsRow icon="download" label="Download your agent data" on_click=open_download />
            </Card>
            <Card>
                <button class="reset-row">"Reset Cobalt"</button>
            </Card>
            <p class="danger-note">
                "Permanently deletes your Muse data, including chat history, files and active tasks."
            </p>
            {move || show_download.get().then(|| view! { <DownloadDataDialog on_close=close_download /> })}
        </div>
    }
}
