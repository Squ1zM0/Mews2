//! Devices, capture c25 (dark mode).
//! Back arrow top left, title Devices centred, plus button top right.
//! Section "This device": one dark card, iPhone 17 Pro, green dot
//! Active, iOS, chevron right. Section "Developer mode": one dark card,
//! Allow community devices, toggle OFF, with the explainer that
//! community devices are not verified by Meta and get full access
//! to the agent.

use crate::components::{Explainer, ScreenHeader, SectionCard, SectionLabel, Toggle};
use leptos::prelude::*;

#[component]
pub fn devices_screen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    // No close control on this screen; the prop is accepted so the
    // screen matches the settings-c interface.
    let _ = on_close;
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <ScreenHeader title="Devices" plus=true on_navigate=nav />
            <SectionLabel label="This device" />
            <SectionCard>
                <div style="display:flex; align-items:center; padding:16px 20px;">
                    <span style="width:56px; height:56px; border-radius:14px; background:#3a3a3c; display:flex; align-items:center; justify-content:center; margin-right:14px; color:#ffffff;">
                        <svg width="34" height="34" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                            <rect x="5" y="2" width="14" height="20" rx="2" ry="2" />
                            <line x1="12" y1="18" x2="12.01" y2="18" />
                        </svg>
                    </span>
                    <div style="flex:1;">
                        <div style="font-size:20px; font-weight:600; color:#ffffff;">"iPhone 17 Pro"</div>
                        <div style="font-size:16px; color:#8e8e93; margin-top:2px;">
                            <span style="color:#30d158;">"● "</span>"Active · iOS"
                        </div>
                    </div>
                    <span style="font-size:22px; color:#8e8e93;">"›"</span>
                </div>
            </SectionCard>
            <SectionLabel label="Developer mode" />
            <SectionCard>
                <div style="display:flex; align-items:center; justify-content:space-between; padding:18px 20px;">
                    <span style="font-size:19px; color:#ffffff;">"Allow community devices"</span>
                    <Toggle initial=false />
                </div>
            </SectionCard>
            <Explainer text="Community devices aren't verified by Mews2 and get full access to your agent." />
        </div>
    }
}
