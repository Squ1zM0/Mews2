//! Upgrade for more Mews2, rebuilt on the flat d20 plans (Dec 6, 2026).
//! Back arrow top left. Heading "Upgrade for more Mews2". "Your key"
//! card (shared app key in use, own NVIDIA key not added), "Request
//! usage" card (requests this minute / today, rate limiting counts
//! requests, never tokens), then the four flat plans (Free, Plus,
//! Pro, Lifetime) and the footer: terms line, full-width blue pill
//! "Upgrade to Plus", dark grey pill "Add your own NVIDIA key" below
//! it. The old c27 screen (Power/Maximum toggle, $20/month, Continue,
//! "Buy more tokens") is gone; fix pass 8 verified no bottom-bar
//! overlap remains on this screen.
//!
//! Fix pass 13, #46: the plan cards are selectable (local selection
//! state, Plus selected by default); the footer pill reads
//! "Upgrade to {selected plan}" and tapping it shows a local note —
//! checkout needs the backend. #19: Back returns to the settings-c
//! root (key "settings-top") via `on_navigate` when provided, else
//! falls back to `on_close` instead of a no-op.

use crate::components::{BluePill, DarkPill, Explainer, ProgressBar, SectionCard, SectionLabel};
use leptos::prelude::*;

/// Flat plans, in order: name, price line, what it includes.
/// Decision d20 (Dec 6, 2026): flat platform fees, not per-token
/// pricing. No token caps, no overage, no metering on any paid
/// tier; the fee pays for the app, hosting, sync, and connectors.
pub const PLANS: &[(&str, &str, &str, bool)] = &[
    (
        "Free",
        "$0",
        "Shared app key at 40 RPM, Lightning only.",
        true,
    ),
    (
        "Plus",
        "$8 / month",
        "Unlimited tokens. Bring your own free NVIDIA key (about two minutes at build.nvidia.com) or stay on the shared app key within fair use.",
        false,
    ),
    (
        "Pro",
        "$20 / month",
        "Unlimited tokens, plus Ultra, vision, and every connector.",
        false,
    ),
    (
        "Lifetime",
        "$200 once + $3 / month, or $500 once",
        "Pay once and the monthly drops.",
        false,
    ),
];

#[component]
pub fn upgrade_screen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let nav = on_navigate;
    // Local selection state (#46). Free is the current plan; Plus is
    // the default selection, matching the old hardcoded footer pill.
    let (selected, set_selected) = signal("Plus");
    let (upgrade_note, set_upgrade_note) = signal(false);
    let (key_note, set_key_note) = signal(false);
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif; display:flex; flex-direction:column;">
            <div style="padding:12px 16px;">
                <button
                    style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; border:none; display:flex; align-items:center; justify-content:center; font-size:26px; color:#ffffff; cursor:pointer;"
                    aria-label="Back"
                    on:click=move |_| {
                        if let Some(cb) = nav {
                            cb.run("settings-top");
                        } else {
                            close.run(());
                        }
                    }
                >
                    "‹"
                </button>
            </div>
            <div style="text-align:center; padding:24px 16px 0 16px;">
                <h1 style="margin:0; font-size:30px; font-weight:700; color:#ffffff;">"Upgrade for more Mews2"</h1>
                <p style="margin:12px 0 0 0; font-size:17px; line-height:1.45; color:#8e8e93;">
                    "Flat monthly pricing. No token caps, no overage, no metering."
                </p>
            </div>
            <SectionLabel label="Your key" />
            <SectionCard>
                <div style="padding:20px;">
                    <div style="display:flex; justify-content:space-between; align-items:baseline;">
                        <span style="font-size:19px; color:#ffffff;">"Shared app key"</span>
                        <span style="font-size:16px; font-weight:600; color:#30d158;">"In use"</span>
                    </div>
                    <div style="font-size:15px; color:#8e8e93; margin-top:4px;">"One shared pool at 40 requests per minute, fair-use queuing"</div>
                    <div style="display:flex; justify-content:space-between; align-items:baseline; margin-top:22px;">
                        <span style="font-size:19px; color:#ffffff;">"Your own NVIDIA key"</span>
                        <span style="font-size:16px; color:#8e8e93;">"Not added"</span>
                    </div>
                    <div style="font-size:15px; color:#8e8e93; margin-top:4px;">"Your own key gets its own 40 requests per minute. It is stored server-side and never shown."</div>
                </div>
            </SectionCard>
            <SectionLabel label="Request usage" />
            <SectionCard>
                <div style="padding:20px;">
                    <div style="display:flex; justify-content:space-between; align-items:baseline;">
                        <span style="font-size:19px; color:#ffffff;">"Requests this minute"</span>
                        <span style="font-size:16px; color:#8e8e93;">"18 of 40"</span>
                    </div>
                    <div style="font-size:15px; color:#8e8e93; margin-top:4px;">"Rate limiting counts requests, never tokens"</div>
                    <ProgressBar pct=45 />
                    <div style="display:flex; justify-content:space-between; align-items:baseline; margin-top:22px;">
                        <span style="font-size:19px; color:#ffffff;">"Requests today"</span>
                        <span style="font-size:16px; color:#ffffff;">"142 requests"</span>
                    </div>
                    <div style="font-size:15px; color:#8e8e93; margin-top:4px;">"A long prompt and a long answer cost one request each, the same as a short one"</div>
                </div>
            </SectionCard>
            <SectionLabel label="Plans" />
            {PLANS
                .iter()
                .map(|(name, price, detail, current)| {
                    let plan = *name;
                    let is_current = *current;
                    view! {
                        <button
                            type="button"
                            style=move || {
                                if selected.get() == plan {
                                    "display:block; width:calc(100% - 32px); background:#2c2c2e; border:2px solid #0a84ff; border-radius:24px; margin:12px 16px; padding:20px; cursor:pointer; text-align:left;"
                                } else {
                                    "display:block; width:calc(100% - 32px); background:#2c2c2e; border:2px solid transparent; border-radius:24px; margin:12px 16px; padding:20px; cursor:pointer; text-align:left;"
                                }
                            }
                            on:click=move |_| set_selected.set(plan)
                        >
                            <div style="display:flex; justify-content:space-between; align-items:baseline;">
                                <span style="font-size:22px; font-weight:700; color:#ffffff;">{plan}</span>
                                {move || if is_current {
                                    view! { <span style="font-size:16px; font-weight:600; color:#30d158;">"Current plan"</span> }.into_any()
                                } else if selected.get() == plan {
                                    view! { <span style="font-size:16px; font-weight:600; color:#0a84ff;">"Selected"</span> }.into_any()
                                } else {
                                    view! { <span></span> }.into_any()
                                }}
                            </div>
                            <div style="font-size:28px; font-weight:700; color:#ffffff; margin-top:8px;">{*price}</div>
                            <div style="font-size:18px; line-height:1.45; color:#ffffff; margin-top:16px; padding-top:16px; border-top:1px solid #38383a;">
                                {*detail}
                            </div>
                        </button>
                    }
                })
                .collect_view()}
            <Explainer text="The fee on every paid tier pays for the app, hosting, sync, and connectors, not for tokens." />
            <div style="padding:24px 16px 24px 16px;">
                <p style="text-align:center; font-size:15px; line-height:1.45; color:#8e8e93; margin:0 0 16px 0;">
                    "By continuing, you agree to the" {" "}
                    <span style="color:#0a84ff;">"Terms of Service"</span>
                    ". "
                    <span style="color:#0a84ff;">"Learn more"</span>
                </p>
                {move || view! {
                    <BluePill
                        label=format!("Upgrade to {}", selected.get())
                        on_click=Callback::new(move |_| set_upgrade_note.set(true))
                    />
                }}
                <div style="height:12px;"></div>
                <DarkPill
                    label="Add your own NVIDIA key"
                    on_click=Callback::new(move |_| set_key_note.set(true))
                />
                {move || upgrade_note.get().then(|| view! {
                    <p style="text-align:center; font-size:15px; line-height:1.45; color:#8e8e93; margin:16px 0 0 0;">
                        {format!("Upgrading to {} needs the backend checkout.", selected.get())}
                    </p>
                })}
                {move || key_note.get().then(|| view! {
                    <p style="text-align:center; font-size:15px; line-height:1.45; color:#8e8e93; margin:16px 0 0 0;">
                        "Your own NVIDIA key is added server-side and never shown here. Key entry needs the backend."
                    </p>
                })}
            </div>
        </div>
    }
}
