//! Report an issue (c8) and Data controls (c9).

use crate::archived::DownloadDataDialog;
use crate::components::*;
use leptos::prelude::*;
use mews2_shared::{clear_mews2_local_state, file_input_first_name, reload_page};

/// Capture c8: Report an issue, logs and diagnostics.
/// The X calls `on_close` when provided (F34); without it the button
/// is inert, as before.
/// Fix pass 13, #21: both Continue buttons go to the describe-problem
/// screen (per c8: a description field plus screenshots/videos via a
/// real file input, local). Submit shows a local confirmation state —
/// the report is saved locally in this frame; actually sending it to
/// Mews2 needs the backend, so there is no fake "sent" state.
#[component]
pub fn ReportIssue(
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let (step, set_step) = signal(0u8);
    let (include_logs, set_include_logs) = signal(true);
    let (description, set_description) = signal(String::new());
    let (attachments, set_attachments) = signal(Vec::<String>::new());
    let (submitted, set_submitted) = signal(false);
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
                {move || match step.get() {
                    0 => view! {
                        <div>
                            <h2 class="dialog-heading">
                                "Would you like to include additional logs and diagnostics?"
                            </h2>
                            <p class="card-body">
                                "Device, account and app information, plus basic operational data, \
                                will be automatically included. Additional logs can include chat \
                                history including messages and their content, app activity, network \
                                information, and crash and device logs. The next screen describes \
                                the problem and adds screenshots or videos. Information chosen \
                                will be sent to Mews2 for review and may be used to improve Mews2."
                            </p>
                            <PillButton
                                label="Include and Continue"
                                kind="blue"
                                on_click=Callback::new(move |_| {
                                    set_include_logs.set(true);
                                    set_step.set(1);
                                })
                            />
                            <button
                                class="link-blue block"
                                on:click=move |_| {
                                    set_include_logs.set(false);
                                    set_step.set(1);
                                }
                            >
                                "Don't Include and Continue"
                            </button>
                        </div>
                    }.into_any(),
                    _ => view! {
                        <div>
                            <h2 class="dialog-heading">"Describe the problem"</h2>
                            <p class="card-body">
                                {move || if include_logs.get() {
                                    "Additional logs and diagnostics will be included."
                                } else {
                                    "Additional logs and diagnostics will not be included."
                                }}
                            </p>
                            <textarea
                                class="paste-field"
                                placeholder="Describe the problem…"
                                rows=6
                                prop:value=move || description.get()
                                on:input=move |ev| set_description.set(event_target_value(&ev))
                            ></textarea>
                            <label class="card-body">
                                "Add screenshots or videos: "
                                <input
                                    type="file"
                                    accept="image/*,video/*"
                                    multiple
                                    on:change=move |ev| {
                                        if let Some(name) = file_input_first_name(&ev) {
                                            set_attachments.update(|list| list.push(name));
                                        }
                                    }
                                />
                            </label>
                            {move || {
                                let list = attachments.get();
                                if list.is_empty() {
                                    ().into_any()
                                } else {
                                    view! {
                                        <Card>
                                            <p class="card-title">"Attached (local preview)"</p>
                                            {list.into_iter().map(|name| view! { <p class="card-body">{name}</p> }).collect_view()}
                                        </Card>
                                    }.into_any()
                                }
                            }}
                            {move || submitted.get().then(|| view! {
                                <p class="card-body">
                                    "Report saved locally in this frame. Sending it to Mews2 needs the backend."
                                </p>
                            })}
                            <PillButton
                                label="Submit report"
                                kind="blue"
                                on_click=Callback::new(move |_| set_submitted.set(true))
                            />
                            <button
                                class="link-blue block"
                                on:click=move |_| set_step.set(0)
                            >
                                "Back"
                            </button>
                        </div>
                    }.into_any(),
                }}
            </section>
        </div>
    }
}

/// Capture c9: Data controls. Reset is named after the agent, Cobalt.
/// The "Download your agent data" row opens the download dialog (F35);
/// the dialog renders only while triggered and dismisses on Cancel,
/// backdrop click, or Escape.
/// Fix pass 13, #37: Reset Cobalt opens a confirmation dialog; on
/// confirm it clears the localStorage-backed local state (every
/// `mews2.*` key: persisted toggles, appearance choices, drafts) and
/// reloads the frame so every toggle re-seeds from its default. Real
/// local effect; backend data — chats, files, tasks — is untouched.
#[component]
pub fn DataControls(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let (show_download, set_show_download) = signal(false);
    let open_download = Callback::new(move |_| set_show_download.set(true));
    let close_download = Callback::new(move |_| set_show_download.set(false));
    let (show_reset, set_show_reset) = signal(false);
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
                    detail="Allow us to use your interactions with Mews2 to develop and improve Mews2"
                    initial=true
                />
            </Card>
            <Card>
                <SettingsRow icon="archive" label="Archived chats" destination="archived" on_navigate=nav />
                <SettingsRow icon="upload" label="Import memory" destination="memory" on_navigate=nav />
                <SettingsRow icon="download" label="Download your agent data" on_click=open_download />
            </Card>
            <Card>
                <button
                    class="reset-row"
                    on:click=move |_| set_show_reset.set(true)
                >
                    "Reset Cobalt"
                </button>
            </Card>
            <p class="danger-note">
                "Permanently deletes your Mews2 data, including chat history, files and active tasks."
            </p>
            {move || show_download.get().then(|| view! { <DownloadDataDialog on_close=close_download /> })}
            {move || show_reset.get().then(|| view! {
                <div
                    class="dialog-overlay"
                    on:click=move |_| set_show_reset.set(false)
                >
                    <div
                        class="dialog-card"
                        role="dialog"
                        aria-label="Reset Cobalt?"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <h2 class="dialog-heading">"Reset Cobalt?"</h2>
                        <p class="card-body">
                            "This clears the local state stored in this browser (settings, toggles, drafts) and reloads the screen. Your chats, files and tasks on the server are untouched."
                        </p>
                        <div class="dialog-buttons">
                            <PillButton label="Cancel" kind="grey" on_click=Callback::new(move |_| set_show_reset.set(false)) />
                            <PillButton
                                label="Reset"
                                kind="grey"
                                on_click=Callback::new(move |_| {
                                    clear_mews2_local_state();
                                    reload_page();
                                })
                            />
                        </div>
                    </div>
                </div>
            })}
        </div>
    }
}
