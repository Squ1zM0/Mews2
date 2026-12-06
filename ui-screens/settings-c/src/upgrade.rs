//! Upgrade for more Muse, capture c27 (dark mode).
//! Back arrow top left. Blue Muse "M" logo top centre. Heading
//! "Upgrade for more Muse". Segmented toggle pill: Power selected,
//! Maximum. Card: $20 / month, 500M weekly Muse tokens, Runs on Muse
//! Wonder, 20 phone calls per day. Bottom: terms footer with Terms of
//! Service and Learn more links, full-width blue pill Continue, dark
//! grey pill Buy more tokens below it.

use crate::components::{BluePill, DarkPill, Segmented};
use leptos::prelude::*;

/// Benefit rows in the price card, in order, with their glyphs.
pub const BENEFITS: &[(&str, &str)] = &[
    ("▤", "500M weekly Muse tokens"),
    ("✦", "Runs on Muse Wonder"),
    ("☎", "20 phone calls per day"),
];

#[component]
pub fn upgrade_screen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    // No close control on this screen; the prop is accepted so the
    // screen matches the settings-c interface.
    let _ = on_close;
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif; display:flex; flex-direction:column;">
            <div style="padding:12px 16px;">
                <button
                    style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; border:none; display:flex; align-items:center; justify-content:center; font-size:26px; color:#ffffff; cursor:pointer;"
                    aria-label="Back"
                    on:click=move |_| nav.run("main")
                >
                    "‹"
                </button>
            </div>
            <div style="text-align:center; padding:24px 16px 0 16px;">
                <div style="font-size:72px; font-weight:800; font-style:italic; color:#0a84ff; line-height:1;">"M"</div>
                <h1 style="margin:28px 0 0 0; font-size:30px; font-weight:700; color:#ffffff;">"Upgrade for more Muse"</h1>
            </div>
            <Segmented left="Power" right="Maximum" />
            <div style="background:#2c2c2e; border-radius:24px; margin:8px 16px; padding:20px;">
                <div style="font-size:28px; font-weight:700; color:#ffffff;">
                    "$20 " <span style="font-size:20px; font-weight:400; color:#8e8e93;">"/ month"</span>
                </div>
                {BENEFITS
                    .iter()
                    .map(|(icon, text)| {
                        view! {
                            <div style="display:flex; align-items:center; padding:16px 0 0 0; margin-top:16px; border-top:1px solid #38383a;">
                                <span style="font-size:22px; width:34px; text-align:center; margin-right:10px;">{*icon}</span>
                                <span style="font-size:18px; color:#ffffff;">{*text}</span>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
            <div style="padding:24px 16px 24px 16px;">
                <p style="text-align:center; font-size:15px; line-height:1.45; color:#8e8e93; margin:0 0 16px 0;">
                    "By continuing, you agree to the" {" "}
                    <span style="color:#0a84ff;">"Terms of Service"</span>
                    ". Subscription renews until canceled. Prices may include taxes. "
                    <span style="color:#0a84ff;">"Learn more"</span>
                </p>
                <BluePill label="Continue" />
                <div style="height:12px;"></div>
                <DarkPill label="Buy more tokens" />
            </div>
        </div>
    }
}
