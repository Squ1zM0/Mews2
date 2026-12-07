//! Archived chats (c10), Import memory (c11), Download dialog (c12).

use crate::components::*;
use leptos::ev;
use leptos::prelude::*;
use mews2_shared::{
    copy_to_clipboard, download_text_file, file_input_first_name, local_export_json,
};

/// The archived chat titles as captured in c10, in order.
/// The titles are recorded as captured (some carry the "…" the capture
/// itself showed); the list no longer truncates them in CSS (F36).
pub const ARCHIVED_CHATS: [&str; 12] = [
    "MOTDHVACR backend vs Price Cal",
    "Test character animation with Leo",
    "Review Google Drive file",
    "How negative content shapes pe…",
    "Accutrol Newsletter",
    "Calculate account token usage",
    "Read two Google Docs",
    "Request honest user interpretation",
    "Store GitHub token for PriceCal s…",
    "Get NEC code book for PriceCal",
    "Fix change password in Leave Tr…",
    "Pirate Animation Project",
];

/// The prompt copied into a chat with another AI provider (c11).
pub const IMPORT_PROMPT: &str =
    "Tell me the durable facts about yourself that your assistant should remember.";

/// Capture c10: Archived chats. A plain list, no icons, no dates.
/// Titles wrap and use the available width (F36).
/// Fix pass 13, #47: tapping a row opens a detail view with a
/// Restore/Unarchive action (local: the chat leaves this list and a
/// confirmation shows; the real unarchive is backend work). #56:
/// zero items render the shared empty state.
#[component]
pub fn ArchivedChats(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let selected = RwSignal::new(None::<&'static str>);
    let restored = RwSignal::new(Vec::<&'static str>::new());
    let restored_note = RwSignal::new(false);
    view! {
        <div class="screen">
            <BackHeader title="Archived chats" on_navigate=nav />
            {move || match selected.get() {
                Some(title) => view! {
                    <div>
                        <p class="grey-label">"Archived chat"</p>
                        <Card>
                            <p class="card-title">{title}</p>
                            <p class="card-body">"Archived from your chat list."</p>
                        </Card>
                        {move || if restored.get().contains(&title) {
                            view! {
                                <p class="card-body">"Restored — it will appear in your chat list. (Local preview; the real unarchive is backend work.)"</p>
                            }.into_any()
                        } else {
                            view! {
                                <PillButton
                                    label="Restore chat"
                                    kind="light-blue"
                                    on_click=Callback::new(move |_| {
                                        restored.update(|r| {
                                            if !r.contains(&title) {
                                                r.push(title);
                                            }
                                        });
                                        restored_note.set(true);
                                    })
                                />
                            }.into_any()
                        }}
                        <p class="card-body">
                            <button
                                class="link-blue"
                                on:click=move |_| selected.set(None)
                            >
                                "Back to archived chats"
                            </button>
                        </p>
                    </div>
                }.into_any(),
                None => view! {
                    <div>
                        <p class="grey-label">"Archived chats"</p>
                        {move || {
                            let done = restored.get();
                            let visible: Vec<&'static str> = ARCHIVED_CHATS
                                .into_iter()
                                .filter(|t| !done.contains(t))
                                .collect();
                            if visible.is_empty() {
                                view! { <p class="mews-empty-state">"No archived chats yet"</p> }.into_any()
                            } else {
                                view! {
                                    <div class="plain-list">
                                        {visible
                                            .into_iter()
                                            .map(|title| {
                                                view! {
                                                    <button
                                                        class="plain-list-item"
                                                        style="display:block; width:100%; text-align:left; background:transparent; border:none; cursor:pointer;"
                                                        on:click=move |_| {
                                                            restored_note.set(false);
                                                            selected.set(Some(title));
                                                        }
                                                    >
                                                        {title}
                                                    </button>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }}
                        {move || restored_note.get().then(|| view! {
                            <p class="card-body">"Chat restored (local preview)."</p>
                        })}
                    </div>
                }.into_any(),
            }}
        </div>
    }
}

/// Capture c11: Import memory.
/// Fix pass 13, #45: Copy writes the prompt to the clipboard for real
/// (with honest "Copied" feedback); Add memory appends the pasted
/// text to a local list; the .zip picker is a real file input that
/// shows the chosen file name — parsing/uploading it is backend-gated.
/// The "Meta AI" part is SKIPPED by ruling d17: Meta AI was dropped
/// from the import list, so "Supported: ChatGPT, Claude, Gemini" is
/// the ruled behaviour, not a gap.
#[component]
pub fn ImportMemory(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let pasted = RwSignal::new(String::new());
    // None = not attempted yet; Some(true) = copied; Some(false) = failed.
    let copied = RwSignal::new(None::<bool>);
    let added = RwSignal::new(Vec::<String>::new());
    let zip_name = RwSignal::new(None::<String>);
    view! {
        <div class="screen">
            <BackHeader title="Import memory" on_navigate=nav />
            <p class="card-body">
                "Copy this prompt into a chat with your other AI provider, then paste the response below."
            </p>
            <Card>
                <p class="card-body prompt-card">{IMPORT_PROMPT}</p>
                <button
                    class="copy-button"
                    on:click=move |_| {
                        copy_to_clipboard(
                            IMPORT_PROMPT,
                            Callback::new(move |ok| copied.set(Some(ok))),
                        );
                    }
                >
                    {move || match copied.get() {
                        Some(true) => "Copied",
                        Some(false) => "Copy failed — select and copy manually",
                        None => "Copy",
                    }}
                </button>
            </Card>
            <h2 class="dialog-heading">"Paste the response here"</h2>
            <textarea
                class="paste-field"
                placeholder="Paste your info here…"
                rows=6
                prop:value=move || pasted.get()
                on:input=move |ev| pasted.set(event_target_value(&ev))
            ></textarea>
            <PillButton
                label="Add memory"
                kind="light-blue"
                on_click=Callback::new(move |_| {
                    let text = pasted.get();
                    if !text.trim().is_empty() {
                        added.update(|list| list.push(text));
                        pasted.set(String::new());
                    }
                })
            />
            {move || {
                let list = added.get();
                if list.is_empty() {
                    ().into_any()
                } else {
                    view! {
                        <Card>
                            <p class="card-title">"Added memories (local preview)"</p>
                            {list.into_iter().map(|m| view! { <p class="card-body">{m}</p> }).collect_view()}
                            <p class="card-body">"These are stored locally in this frame. Teaching them to the agent needs the backend."</p>
                        </Card>
                    }.into_any()
                }
            }}
            <p class="card-body">
                "Your agent will read this and remember the durable facts. This is not a verbatim copy."
            </p>
            <SectionLabel text="Import chats" />
            <p class="card-body">
                "Export your chats from a supported AI assistant and upload the .zip file to Mews2."
            </p>
            <p class="card-body">"Supported: ChatGPT, Claude, Gemini"</p>
            <label class="card-body">
                "Choose a .zip file: "
                <input
                    type="file"
                    accept=".zip,application/zip"
                    on:change=move |ev| {
                        zip_name.set(file_input_first_name(&ev));
                    }
                />
            </label>
            {move || zip_name.get().map(|name| view! {
                <p class="card-body">
                    "Selected: " {name} " — parsing and uploading the export needs the backend."
                </p>
            })}
        </div>
    }
}

/// Capture c12: Download your agent data dialog (F35). This is ONLY the
/// dialog, rendered by `DataControls` while triggered; it no longer
/// renders permanently over the page. Cancel, the backdrop, and Escape
/// all dismiss it via `on_close`.
/// Fix pass 13, #36: Download downloads a real file — a JSON export of
/// the locally-available data/settings (filename
/// `mews2-agent-data-export.json`). Honest scope: localStorage-backed
/// settings, toggles and drafts only. Chats, files and server data
/// are not in this export until the backend export lands.
#[component]
pub fn DownloadDataDialog(
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    if let Some(cb) = on_close {
        let handle = window_event_listener(ev::keydown, move |ev| {
            if ev.key() == "Escape" {
                cb.run(());
            }
        });
        on_cleanup(move || handle.remove());
    }
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let downloaded = RwSignal::new(false);
    view! {
        <div
            class="dialog-overlay"
            on:click=move |_| close.run(())
        >
            <div
                class="dialog-card"
                role="dialog"
                aria-label="Download your agent data"
                on:click=move |ev| ev.stop_propagation()
            >
                <h2 class="dialog-heading">"Download your agent data?"</h2>
                <p class="card-body">
                    "This will download a copy of your chats, files and other agent data."
                </p>
                <p class="card-body">
                    "Local export: your settings, toggles and drafts stored in this browser. Chats and files need the backend export."
                </p>
                {move || downloaded.get().then(|| view! {
                    <p class="card-body">"Export downloaded: mews2-agent-data-export.json"</p>
                })}
                <div class="dialog-buttons">
                    <PillButton label="Cancel" kind="grey" on_click=close />
                    <PillButton
                        label="Download"
                        kind="grey"
                        on_click=Callback::new(move |_| {
                            downloaded.set(download_text_file(
                                "mews2-agent-data-export.json",
                                &local_export_json(),
                            ));
                        })
                    />
                </div>
            </div>
        </div>
    }
}
