//! Long-press menu, captures c48-c49.
//!
//! Long-pressing a message opens floating elements over the dimmed chat.
//! On an assistant message (c48): a floating reaction tray pill above the
//! message with thumbs up, red heart, laughing face, surprised face, crying
//! face, praying hands, fire, party popper, and a plus button for more
//! reactions; below it a dark menu card with Reply, Copy, Select, Share.
//! On the user's own message (c49): a dark menu card with Reply, Copy,
//! Select, and Delete in red with a red trash icon. No Share row and no
//! reaction tray are visible in that shot. The rows differ by message
//! ownership; that difference is live-observed, not assumed.

use crate::components::{RED, SURFACE, TEXT};
use crate::data::REACTIONS;
use leptos::prelude::*;

/// Which message the menu is open on. The rows change with ownership.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MessageOwner {
    /// An assistant message: reaction tray plus Reply, Copy, Select, Share.
    Assistant,
    /// The user's own message: Reply, Copy, Select, Delete in red.
    Own,
}

/// The long-press menu for one message.
#[component]
pub fn LongPressMenu(
    /// Who owns the message the menu was opened on.
    owner: MessageOwner,
    /// Optional callback when a row is chosen; receives the row label.
    #[prop(optional)]
    on_pick: Option<Callback<&'static str>>,
) -> impl IntoView {
    // One callback, cloned into every row, so no row relies on a closure
    // being Copy. The outer Option stays None when no callback was given.
    let pick = Callback::new(move |label: &'static str| {
        if let Some(cb) = on_pick {
            cb.run(label);
        }
    });
    let show_tray = owner == MessageOwner::Assistant;

    view! {
        <div style="position:fixed;inset:0;background:rgba(0,0,0,0.55);display:flex;flex-direction:column;align-items:center;justify-content:center;gap:12px;z-index:50;font-family:-apple-system,Helvetica,Arial,sans-serif;">
            {show_tray.then(|| view! { <ReactionTray /> })}
            <div style=format!(
                "background:{SURFACE};border-radius:20px;padding:8px 0;min-width:300px;box-shadow:0 8px 32px rgba(0,0,0,0.5);"
            )>
                <MenuRow label="Reply" icon="↩️" on_pick=pick.clone() />
                <MenuRow label="Copy" icon="📄" on_pick=pick.clone() />
                <MenuRow label="Select" icon="▣" on_pick=pick.clone() />
                {match owner {
                    MessageOwner::Assistant => {
                        view! { <MenuRow label="Share" icon="↗️" on_pick=pick.clone() /> }.into_any()
                    }
                    MessageOwner::Own => {
                        view! { <MenuRow label="Delete" icon="🗑️" danger=true on_pick=pick.clone() /> }.into_any()
                    }
                }}
            </div>
        </div>
    }
}

/// The floating reaction tray pill, capture c48.
#[component]
pub fn ReactionTray() -> impl IntoView {
    view! {
        <div style=format!(
            "background:{SURFACE};border-radius:999px;padding:10px 14px;display:flex;align-items:center;gap:14px;box-shadow:0 8px 32px rgba(0,0,0,0.5);"
        )>
            {REACTIONS.iter().map(|r| view! {
                <button aria-label="React" style="background:none;border:none;font-size:28px;cursor:pointer;padding:0;">{*r}</button>
            }).collect_view()}
            <button aria-label="More reactions" style="background:none;border:none;font-size:26px;cursor:pointer;padding:0;color:#e5e5e7;">"＋"</button>
        </div>
    }
}

/// One row in the menu card.
#[component]
fn MenuRow(
    label: &'static str,
    icon: &'static str,
    /// True for Delete: red text and red icon.
    #[prop(default = false)]
    danger: bool,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let color = if danger { RED } else { TEXT };
    view! {
        <button
            on:click=move |_| on_pick.run(label)
            style=format!(
                "display:flex;align-items:center;gap:14px;width:100%;background:none;border:none;color:{color};font-size:19px;text-align:left;padding:12px 20px;cursor:pointer;"
            )
        >
            <span style="width:28px;text-align:center;">{icon}</span>
            <span>{label}</span>
        </button>
    }
}
