//! Devices, capture c25 (dark mode).
//! Back arrow top left, title Devices centred, plus button top right.
//! Section "This device": one dark card, iPhone 17 Pro, green dot
//! Active, iOS, chevron right. Section "Developer mode": one dark card,
//! Allow community devices, toggle OFF, with the explainer that
//! community devices are not verified by Meta and get full access
//! to the agent.
//!
//! Fix pass 13, #44: the iPhone row opens a local detail panel and
//! "+" opens a local add-device panel (frame only — pairing a device
//! needs the backend). No capture shows either destination. #27/#40:
//! the toggle is the shared persisted Toggle. #19: Back falls back
//! to `on_close` when `on_navigate` is absent (see ScreenHeader).

use crate::components::{Explainer, ScreenHeader, SectionCard, SectionLabel, Toggle};
use leptos::prelude::*;

#[component]
pub fn devices_screen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    // Fix pass 13, #19: Back goes to the settings-c root ("settings-top")
    // when the app passes `on_navigate`, else falls back to `on_close`.
    // (Leptos optional props take the inner type, not Option, so the
    // choice is made here and handed to ScreenHeader as one callback.)
    let back = match on_navigate {
        Some(cb) => Callback::new(move |_| cb.run("settings-top")),
        None => close,
    };
    let (detail_open, set_detail_open) = signal(false);
    let (show_add, set_show_add) = signal(false);
    let open_add = Callback::new(move |_| set_show_add.set(true));
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <ScreenHeader
                title="Devices"
                plus=true
                on_back=back
                on_plus=open_add
            />
            {move || if detail_open.get() {
                view! {
                    <div>
                        <SectionLabel label="This device" />
                        <SectionCard>
                            <div style="padding:20px;">
                                <div style="font-size:22px; font-weight:600; color:#ffffff;">"iPhone 17 Pro"</div>
                                <div style="font-size:16px; color:#8e8e93; margin-top:4px;">
                                    <span style="color:#30d158;">"● "</span>"Active · iOS"
                                </div>
                                <p style="font-size:16px; line-height:1.45; color:#8e8e93;">
                                    "Renaming or removing a device needs the backend."
                                </p>
                                <button
                                    style="background:transparent; border:none; padding:0; font-size:17px; color:#0a84ff; cursor:pointer;"
                                    on:click=move |_| set_detail_open.set(false)
                                >
                                    "Back to Devices"
                                </button>
                            </div>
                        </SectionCard>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div>
                        <SectionLabel label="This device" />
                        <SectionCard>
                            <button
                                type="button"
                                style="display:flex; align-items:center; width:100%; padding:16px 20px; background:transparent; border:none; cursor:pointer; text-align:left;"
                                on:click=move |_| set_detail_open.set(true)
                            >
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
                            </button>
                        </SectionCard>
                        <SectionLabel label="Developer mode" />
                        <SectionCard>
                            <div style="display:flex; align-items:center; justify-content:space-between; padding:18px 20px;">
                                <span style="font-size:19px; color:#ffffff;">"Allow community devices"</span>
                                <Toggle initial=false key="toggle.devices-allow-community" />
                            </div>
                        </SectionCard>
                        <Explainer text="Community devices aren't verified by Mews2 and get full access to your agent." />
                    </div>
                }.into_any()
            }}
            {move || show_add.get().then(|| view! {
                <SectionCard>
                    <div style="padding:20px;">
                        <div style="font-size:22px; font-weight:700; color:#ffffff;">"Add a device"</div>
                        <p style="font-size:16px; line-height:1.45; color:#8e8e93;">
                            "Pairing a new device needs the backend. Nothing is paired by this panel."
                        </p>
                        <button
                            style="background:transparent; border:none; padding:0; font-size:17px; color:#0a84ff; cursor:pointer;"
                            on:click=move |_| set_show_add.set(false)
                        >
                            "Close"
                        </button>
                    </div>
                </SectionCard>
            })}
        </div>
    }
}
