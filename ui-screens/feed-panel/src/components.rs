//! Small local components, self-contained for this crate.
//!
//! These mirror the shared component set the S5 UI core agent defines.
//! When that set lands, swap these for the shared ones, keeping the same
//! props and the same rendered shape.

use leptos::prelude::*;

/// Dark theme tokens taken from the captures: near-black background, dark
/// grey surfaces, white text, muted grey secondary text.
pub const BG: &str = "#000000";
pub const SURFACE: &str = "#1c1c1e";
pub const SURFACE_RAISED: &str = "#2c2c2e";
pub const TEXT: &str = "#ffffff";
pub const MUTED: &str = "#98989d";
pub const LINK: &str = "#0a84ff";
pub const PINK: &str = "#ff7ab8";
pub const RED: &str = "#ff3b30";

/// A rounded dark pill, as used for the Feed prompt and the bottom navbar.
#[component]
pub fn Pill(children: Children) -> impl IntoView {
    view! {
        <div style=format!(
            "background:{SURFACE};border-radius:999px;padding:12px 20px;color:{MUTED};"
        )>
            {children()}
        </div>
    }
}

/// One row in a list: an optional icon on the left, a label, and an
/// optional trailing mark on the right.
#[component]
pub fn PanelRow(
    /// Row label.
    label: &'static str,
    /// Optional leading icon or emoji.
    #[prop(optional)]
    icon: &'static str,
    /// True when the row is the current one; it renders highlighted.
    #[prop(default = false)]
    current: bool,
    /// Optional trailing mark, e.g. a pin icon or an unread dot.
    #[prop(optional)]
    trailing: &'static str,
) -> impl IntoView {
    let bg = if current {
        SURFACE_RAISED
    } else {
        "transparent"
    };
    view! {
        <div style=format!(
            "display:flex;align-items:center;gap:12px;padding:10px 16px;background:{bg};border-radius:12px;color:{TEXT};"
        )>
            <span style="width:24px;text-align:center;">{icon}</span>
            <span style="flex:1;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;">
                {label}
            </span>
            <span style="color:#8e8e93;">{trailing}</span>
        </div>
    }
}

/// A small uppercase section heading, as in TABS and SIDE CHATS.
#[component]
pub fn SectionHeading(label: &'static str) -> impl IntoView {
    view! {
        <div style=format!(
            "padding:18px 16px 6px;color:{MUTED};font-size:13px;font-weight:600;letter-spacing:0.5px;"
        )>
            {label}
        </div>
    }
}

/// A circular dark icon button, as used in the chat and Feed headers.
#[component]
pub fn CircleButton(label: &'static str) -> impl IntoView {
    view! {
        <button
            aria-label=label
            style=format!(
                "width:48px;height:48px;border-radius:50%;background:{SURFACE};border:1px solid #3a3a3c;color:{TEXT};font-size:22px;cursor:pointer;"
            )
        >
            {label}
        </button>
    }
}
