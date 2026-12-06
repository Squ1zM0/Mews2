//! Archived chats (c10), Import memory (c11), Download dialog (c12).

use crate::components::*;
use leptos::prelude::*;

/// The archived chat titles as captured in c10, in order.
/// Titles truncate with an ellipsis, exactly as shown on screen.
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

/// Capture c10: Archived chats. A plain white list, no icons, no dates.
#[component]
pub fn ArchivedChats() -> impl IntoView {
    view! {
        <div class="screen">
            <BackHeader title="Archived chats" />
            <p class="grey-label">"Archived chats"</p>
            <div class="plain-list">
                {ARCHIVED_CHATS
                    .into_iter()
                    .map(|title| {
                        view! { <div class="plain-list-item">{title}</div> }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

/// Capture c11: Import memory.
#[component]
pub fn ImportMemory() -> impl IntoView {
    view! {
        <div class="screen">
            <BackHeader title="Import memory" />
            <p class="card-body">
                "Copy this prompt into a chat with your other AI provider, then paste the response below."
            </p>
            <Card>
                <p class="card-body prompt-card">
                    "Tell me the durable facts about yourself that your assistant should remember."
                </p>
                <button class="copy-button">"Copy"</button>
            </Card>
            <h2 class="dialog-heading">"Paste the response here"</h2>
            <textarea
                class="paste-field"
                placeholder="Paste your info here…"
                rows=6
            ></textarea>
            <PillButton label="Add memory" kind="light-blue" />
            <p class="card-body">
                "Your agent will read this and remember the durable facts. This is not a verbatim copy."
            </p>
            <SectionLabel text="Import chats" />
            <p class="card-body">
                "Export your chats from a supported AI assistant and upload the .zip file to Muse."
            </p>
            <p class="card-body">"Supported: ChatGPT, Claude, Gemini, Meta AI"</p>
        </div>
    }
}

/// Capture c12: Download your agent data dialog, over a dimmed
/// Data controls screen.
#[component]
pub fn DownloadDataDialog() -> impl IntoView {
    view! {
        <div class="screen dimmed-behind">
            <BackHeader title="Data controls" />
            <div class="dialog-overlay">
                <div class="dialog-card" role="dialog" aria-label="Download your agent data">
                    <h2 class="dialog-heading">"Download your agent data?"</h2>
                    <p class="card-body">
                        "This will download a copy of your chats, files and other agent data."
                    </p>
                    <div class="dialog-buttons">
                        <PillButton label="Cancel" kind="grey" />
                        <PillButton label="Download" kind="grey" />
                    </div>
                </div>
            </div>
        </div>
    }
}
