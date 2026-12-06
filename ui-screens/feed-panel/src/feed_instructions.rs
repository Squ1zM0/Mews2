//! Feed instructions editor, capture c35.
//!
//! A card titled "Feed instructions" with the explainer "Your feed is
//! powered by the instructions below. Any edits you make to this prompt will
//! apply to future posts on the feed." Below it, the prompt text in a large
//! editable area. Two pill buttons below the card: Cancel left, Save right.
//! Save is greyed out while the text is unchanged, exactly as in the
//! capture; editing the text enables it. The Feed screen sits behind the
//! card, dimmed.

use crate::components::{BG, MUTED, SURFACE, TEXT};
use crate::data::FEED_PROMPT;
use leptos::prelude::*;

/// The editor as a sheet over the Feed screen.
#[component]
pub fn FeedInstructionsEditor() -> impl IntoView {
    let (draft, set_draft) = signal(FEED_PROMPT.to_string());
    let (saved, set_saved) = signal(FEED_PROMPT.to_string());
    let changed = move || draft.get() != saved.get();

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
                    on:click=move |_| set_draft.set(saved.get())
                    style=format!(
                        "flex:1;background:{SURFACE};color:{TEXT};border:none;border-radius:999px;padding:18px 0;font-size:22px;cursor:pointer;"
                    )
                >
                    "Cancel"
                </button>
                <button
                    disabled=move || !changed()
                    on:click=move |_| set_saved.set(draft.get())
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
                "A real change to the prompt starts a fresh generation right away. Re-saving the same text starts nothing."
            </p>
        </div>
    }
}
