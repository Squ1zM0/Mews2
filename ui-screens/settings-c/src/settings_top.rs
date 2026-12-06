//! Settings top, capture c26 (dark mode). Same content as c3 in light
//! mode: X close top right, heading Settings, Free plan card with the
//! usage bars, Upgrade link in blue, then the rows card: Connectors,
//! Devices, Wallet, Secure credentials store, Permissions, Messaging
//! channels, Notifications (partially visible at the bottom of the
//! capture). Settings follows the system theme; this is the dark form.
//! Rows use the same SVG line icon set as Main (F9). The X closes via
//! `on_close` (F34); rows navigate via `on_navigate` (F33).

use crate::components::{IconRow, ProgressBar};
use leptos::prelude::*;

/// Rows in the first rows card of c26, in order: icon key (see
/// `SettingsCIcon`), label, navigation destination.
pub const TOP_ROWS: &[(&str, &str, &str)] = &[
    ("connectors", "Connectors", "connectors"),
    ("devices", "Devices", "devices"),
    ("wallet", "Wallet", "wallet"),
    ("credentials", "Secure credentials store", "credentials"),
    ("permissions", "Permissions", "permissions"),
    ("messaging", "Messaging channels", "messaging"),
    ("notifications", "Notifications", "notifications"),
];

#[component]
pub fn settings_top_dark(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <div style="display:flex; justify-content:flex-end; padding:12px 16px 0 16px;">
                <button
                    style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; border:none; display:flex; align-items:center; justify-content:center; font-size:22px; color:#ffffff; cursor:pointer;"
                    aria-label="Close"
                    on:click=move |_| {
                        if let Some(cb) = on_close {
                            cb.run(());
                        }
                    }
                >
                    "✕"
                </button>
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
                    <button
                        style="background:transparent; border:none; padding:0; font-size:19px; color:#0a84ff; cursor:pointer;"
                        on:click=move |_| nav.run("upgrade")
                    >
                        "Upgrade"
                    </button>
                </div>
            </div>
            <div style="background:#2c2c2e; border-radius:24px; margin:16px; overflow:hidden;">
                {TOP_ROWS
                    .iter()
                    .map(|(icon, label, dest)| {
                        view! { <IconRow icon=*icon label=*label destination=*dest on_navigate=nav /> }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
