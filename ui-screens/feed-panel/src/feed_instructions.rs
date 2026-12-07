//! Feed instructions editor, capture c35.
//!
//! A card titled "Feed instructions" with the explainer "Your feed is
//! powered by the instructions below. Any edits you make to this prompt will
//! apply to future posts on the feed." Below it, the prompt text in a large
//! editable area. Two pill buttons below the card: Cancel left, Save right.
//! Save is greyed out while the text is unchanged, exactly as in the
//! capture; editing the text enables it. The Feed screen sits behind the
//! card, dimmed.
//!
//! Fix pass 13, #32: the editor shares ONE saved-prompt signal with the
//! Feed pill (`crate::feed::feed_prompt_signal`) — the draft here is a
//! scratch copy so Cancel can revert, and Save commits the draft to the
//! shared signal and persists it to localStorage, then closes via
//! `on_close`. Generation itself is backend work, function phase: this
//! build saves the brief locally and says so under the buttons.

use crate::components::{BG, MUTED, SURFACE, TEXT};
use crate::feed::{feed_prompt_signal, persist_feed_prompt};
use leptos::prelude::*;

/// The editor as a sheet over the Feed screen. `on_close` runs after
/// Save commits the draft and after Cancel reverts it; with no callback
/// the buttons still update the local state (standalone-demo behaviour).
#[component]
pub fn FeedInstructionsEditor(
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let saved = feed_prompt_signal();
    let (draft, set_draft) = signal(saved.get_untracked());
    let changed = move || draft.get() != saved.get();
    let on_close = on_close.unwrap_or_else(|| Callback::new(|_| {}));

    view! {
        <div style=format!("background:{BG};color:{TEXT};min-height:100vh;padding:24px 16px;font-family:-apple-system,Helvetica,Arial,sans-serif;")>
            <div style=format!("background:{SURFACE};border-radius:28px;padding:28px 24px;")>
                <h2 style="font-size:30px;font-weight:700;margin:0 0 12px;">"Feed instructions"</h2>
                <p style=format!("color:{MUTED};font-size:19px;line-height:1.45;margin:0 0 24px;")>
                    "Your feed is powered by the instructions below. Any edits you make to this prompt will apply to future posts on the feed."
                </p>
                <textarea
                    prop:value=draft
                    on:input=move |ev| set_draft.set(event_target_value(&ev))
                    rows="8"
                    style=format!(
                        "width:100%;box-sizing:border-box;background:transparent;border:none;outline:none;color:{TEXT};font-size:22px;line-height:1.4;font-family:inherit;resize:none;"
                    )
                />
            </div>
            <div style="display:flex;gap:16px;margin-top:20px;">
                <button
                    on:click=move |_| {
                        set_draft.set(saved.get());
                        on_close.run(());
                    }
                    style=format!(
                        "flex:1;background:{SURFACE};color:{TEXT};border:none;border-radius:999px;padding:18px 0;font-size:22px;cursor:pointer;"
                    )
                >
                    "Cancel"
                </button>
                <button
                    disabled=move || !changed()
                    on:click=move |_| {
                        let text = draft.get();
                        saved.set(text.clone());
                        persist_feed_prompt(&text);
                        on_close.run(());
                    }
                    style=move || {
                        let enabled = changed();
                        format!(
                            "flex:1;background:{SURFACE};color:{};border:none;border-radius:999px;padding:18px 0;font-size:22px;cursor:{};",
                            if enabled { "#0a84ff" } else { "#636366" },
                            if enabled { "pointer" } else { "default" },
                        )
                    }
                >
                    "Save"
                </button>
            </div>
            <p style=format!("color:{MUTED};font-size:15px;margin-top:16px;")>
                "Saving stores the brief on this device. A real change to the prompt starts a fresh generation right away once backend generation lands; re-saving the same text starts nothing."
            </p>
        </div>
    }
}
