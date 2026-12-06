//! Settings top, capture c26 (dark mode). Same content as c3 in light
//! mode: X close top right, heading Settings, Free plan card with the
//! usage bars, Upgrade link in blue, then the rows card: Connectors,
//! Devices, Wallet, Secure credentials store, Permissions, Messaging
//! channels, Notifications (partially visible at the bottom of the
//! capture). Settings follows the system theme; this is the dark form.

use crate::components::{IconRow, ProgressBar};
use leptos::prelude::*;

/// Rows in the first rows card of c26, in order, with the glyph shown
/// in the capture.
pub const TOP_ROWS: &[(&str, &str)] = &[
    ("▦", "Connectors"),
    ("▣", "Devices"),
    ("▤", "Wallet"),
    ("⚿", "Secure credentials store"),
    ("✋", "Permissions"),
    ("💬", "Messaging channels"),
    ("🔔", "Notifications"),
];

#[component]
pub fn settings_top_dark() -> impl IntoView {
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <div style="display:flex; justify-content:flex-end; padding:12px 16px 0 16px;">
                <span style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; display:flex; align-items:center; justify-content:center; font-size:22px; color:#ffffff;">"✕"</span>
            </div>
            <h1 style="margin:8px 20px 16px 20px; font-size:34px; font-weight:700; color:#ffffff;">"Settings"</h1>
            <div style="background:#2c2c2e; border-radius:24px; margin:0 16px; padding:20px;">
                <div style="display:flex; justify-content:space-between; align-items:baseline;">
                    <span style="font-size:19px; color:#ffffff;">"Free plan"</span>
                    <span style="font-size:16px; color:#8e8e93;">"100% used"</span>
                </div>
                <div style="font-size:15px; color:#8e8e93; margin-top:4px;">"Weekly limit resets on Dec 6"</div>
                <ProgressBar pct=100 />
                <div style="display:flex; justify-content:space-between; align-items:baseline; margin-top:22px;">
                    <span style="font-size:19px; color:#ffffff;">"Additional tokens"</span>
                    <span style="font-size:16px; color:#8e8e93;">"41% used (4.1B tokens left)"</span>
                </div>
                <div style="font-size:15px; color:#8e8e93; margin-top:4px;">"Never expires"</div>
                <ProgressBar pct=41 />
                <div style="border-top:1px solid #38383a; margin-top:20px; padding-top:16px;">
                    <span style="font-size:19px; color:#0a84ff;">"Upgrade"</span>
                </div>
            </div>
            <div style="background:#2c2c2e; border-radius:24px; margin:16px; overflow:hidden;">
                {TOP_ROWS
                    .iter()
                    .map(|(icon, label)| {
                        view! { <IconRow icon=*icon label=*label /> }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
