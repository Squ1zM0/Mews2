//! Side panel, captures c37-c39.
//!
//! Dark panel over the chat. Heading "Cobalt". Section TABS: Main chat,
//! Feed, Ideas, Goals, Library, each with its icon. Then a Connectors row
//! with a grid icon, followed by the spaces list. No SPACES heading is
//! visible in the capture, so none is rendered. Scrolling down shows the
//! SIDE CHATS section: pinned chats with a pin icon, the current chat
//! highlighted, and an unread blue dot where one is present. Bottom bar:
//! settings gear, Search pill, compose icon.

use crate::components::{PanelRow, SectionHeading};
use crate::components::{BG, MUTED, TEXT};
use crate::data::{SIDE_CHATS, SPACES, TABS};
use leptos::prelude::*;

/// The whole side panel.
#[component]
pub fn SidePanel() -> impl IntoView {
    view! {
        <div style=format!(
            "background:{BG};color:{TEXT};width:340px;max-width:88vw;min-height:100vh;display:flex;flex-direction:column;font-family:-apple-system,Helvetica,Arial,sans-serif;"
        )>
            <h2 style="font-size:28px;font-weight:700;margin:0;padding:20px 16px 4px;">"Cobalt"</h2>
            <div style="flex:1;overflow-y:auto;padding-bottom:16px;">
                <SectionHeading label="TABS" />
                {TABS.iter().map(|tab| view! { <PanelRow label=tab.label icon=tab.icon /> }).collect_view()}
                <div style="height:8px;" />
                <PanelRow label="Connectors" icon="▦" />
                {SPACES.iter().map(|space| view! { <PanelRow label=space.label icon=space.icon /> }).collect_view()}
                <div>
                    <PanelRow label="Create a space" icon="＋" />
                </div>
                <SectionHeading label="SIDE CHATS" />
                {SIDE_CHATS.iter().map(|chat| {
                    let trailing = if chat.pinned { "📌" } else if chat.unread { "🔵" } else { "" };
                    view! { <PanelRow label=chat.label current=chat.current trailing=trailing /> }
                }).collect_view()}
            </div>
            <div style="display:flex;align-items:center;gap:12px;padding:14px 16px;border-top:1px solid #2c2c2e;">
                <button aria-label="Settings" style="background:none;border:none;font-size:24px;cursor:pointer;">"⚙️"</button>
                <div style="flex:1;background:#1c1c1e;border-radius:999px;padding:10px 16px;color:#8e8e93;font-size:17px;">
                    "Search"
                </div>
                <button aria-label="New chat" style="background:none;border:none;font-size:24px;cursor:pointer;">"✎"</button>
            </div>
            <p style=format!("color:{MUTED};font-size:13px;padding:0 16px 12px;margin:0;")>
                "Tabs reorder by long-press drag in the TABS and SPACES sections."
            </p>
        </div>
    }
}
