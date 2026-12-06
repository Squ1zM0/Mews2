//! Small self-contained building blocks for the Settings batch two screens.
//! These are local to this crate: the shared component set from the S5 UI
//! core agent may not exist yet, so nothing here imports it. The class names
//! match the CSS in `SETTINGS_B_CSS` below, which the root component renders
//! once inside a `<style>` element.

use leptos::prelude::*;

/// The full stylesheet for this crate's screens. Light theme is the default;
/// a screen that is dark in its capture renders inside `.theme-dark`.
pub const SETTINGS_B_CSS: &str = r#"
.sb-screen { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; min-height: 100vh; background: #f2f2f7; color: #000; padding: 0 0 48px; }
.sb-screen.theme-dark { background: #000; color: #fff; }
.sb-back { display: flex; align-items: center; gap: 12px; padding: 28px 20px 8px; }
.sb-back-btn { width: 44px; height: 44px; border-radius: 50%; border: none; background: #fff; color: #000; font-size: 28px; line-height: 1; cursor: pointer; box-shadow: 0 1px 4px rgba(0,0,0,.12); display: flex; align-items: center; justify-content: center; }
.theme-dark .sb-back-btn { background: #2c2c2e; color: #fff; }
.sb-back-title { flex: 1; text-align: center; font-size: 22px; font-weight: 700; margin-right: 44px; }
.sb-card { background: #fff; border-radius: 24px; margin: 16px; padding: 4px 20px; box-shadow: 0 1px 3px rgba(0,0,0,.06); }
.theme-dark .sb-card { background: #2c2c2e; box-shadow: none; }
.sb-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 18px 0; font-size: 19px; }
.sb-row + .sb-row { border-top: 1px solid #e5e5ea; }
.theme-dark .sb-row + .sb-row { border-top-color: #3a3a3c; }
.sb-row-label { font-weight: 400; }
.sb-row-value { color: #8e8e93; display: flex; align-items: center; gap: 8px; }
.sb-chevron { color: #c7c7cc; font-size: 26px; line-height: 1; }
.sb-section { margin: 28px 20px 0; font-size: 17px; color: #6e6e73; }
.theme-dark .sb-section { color: #98989d; }
.sb-footnote { margin: 12px 20px 0; font-size: 16px; line-height: 1.4; color: #6e6e73; }
.theme-dark .sb-footnote { color: #98989d; }
.sb-toggle { width: 56px; height: 34px; border-radius: 17px; border: none; background: #d1d1d6; cursor: pointer; position: relative; flex-shrink: 0; padding: 0; transition: background .15s; }
.sb-toggle.on { background: #0a7aff; }
.sb-toggle-knob { position: absolute; top: 2px; left: 2px; width: 30px; height: 30px; border-radius: 50%; background: #fff; box-shadow: 0 1px 3px rgba(0,0,0,.3); transition: left .15s; }
.sb-toggle.on .sb-toggle-knob { left: 24px; }
.sb-pill { display: inline-flex; align-items: center; gap: 6px; border: 1px solid #e5e5ea; background: #fff; border-radius: 999px; padding: 10px 18px; font-size: 18px; cursor: pointer; color: #000; }
.theme-dark .sb-pill { background: #2c2c2e; border-color: #3a3a3c; color: #fff; }
.sb-pill.active { border-color: #0a7aff; color: #0a7aff; }
.sb-search { display: flex; align-items: center; gap: 10px; background: #fff; border-radius: 999px; margin: 16px; padding: 14px 20px; font-size: 19px; color: #8e8e93; box-shadow: 0 1px 3px rgba(0,0,0,.06); }
.sb-search input { border: none; outline: none; font-size: 19px; flex: 1; background: transparent; color: #000; }
.sb-search input::placeholder { color: #b0b0b5; }
.sb-empty { text-align: center; color: #6e6e73; font-size: 20px; line-height: 1.5; margin: 45vh 32px 0; }
.sb-center-title { text-align: center; font-size: 30px; font-weight: 700; margin: 24px 24px 0; }
.sb-center-sub { text-align: center; color: #6e6e73; font-size: 19px; margin: 16px 24px 0; }
.sb-danger { color: #d70015; }
.sb-red-card { color: #d70015; font-size: 19px; cursor: pointer; }
.sb-radio-title { font-size: 19px; }
.sb-radio-sub { font-size: 16px; color: #8e8e93; margin-top: 4px; line-height: 1.35; }
.sb-check { font-size: 26px; color: #000; }
.theme-dark .sb-check { color: #fff; }
.sb-play { width: 40px; height: 40px; border: none; background: transparent; color: #000; font-size: 26px; cursor: pointer; flex-shrink: 0; }
.theme-dark .sb-play { color: #fff; }
.sb-voice-name { font-size: 20px; font-weight: 600; }
.sb-voice-traits { font-size: 17px; color: #8e8e93; margin-top: 3px; }
.sb-theme-row { display: flex; gap: 18px; overflow-x: auto; padding: 20px; background: #fff; border-radius: 24px; margin: 16px; }
.sb-theme-circle { width: 64px; height: 64px; border-radius: 50%; flex-shrink: 0; border: 3px solid transparent; cursor: pointer; display: flex; align-items: center; justify-content: center; font-size: 13px; font-weight: 700; color: #555; }
.sb-theme-circle.selected { border-color: #a3a3ad; }
.sb-stepper { display: flex; align-items: center; gap: 6px; color: #8e8e93; }
.sb-stepper-btn { border: none; background: transparent; font-size: 18px; color: #8e8e93; cursor: pointer; padding: 2px 4px; }
.sb-mockup { width: 280px; margin: 24px auto 0; border: 3px solid #c9c9d1; border-radius: 36px; background: #fff; padding: 28px 20px 40px; }
.sb-mockup-avatar { width: 72px; height: 72px; border-radius: 50%; margin: 0 auto; background: #ececf1; display: flex; align-items: center; justify-content: center; font-size: 12px; color: #666; text-align: center; }
.sb-mockup-name { text-align: center; font-weight: 700; font-size: 15px; margin-top: 6px; }
.sb-mockup-bar { height: 44px; border-radius: 14px; background: #c9c9d6; margin-top: 16px; }
.sb-mockup-bar.light { background: #e8e8ec; }
.sb-gift { width: 140px; height: 140px; margin: 48px auto 0; position: relative; }
.sb-gift-box { position: absolute; inset: 20px 0 0; background: #bcd8f5; border-radius: 10px; }
.sb-gift-ribbon-v { position: absolute; left: 50%; top: 8px; bottom: 0; width: 22px; margin-left: -11px; background: #1f4fd8; border-radius: 4px; }
.sb-gift-ribbon-h { position: absolute; left: 0; right: 0; top: 52px; height: 22px; background: #1f4fd8; }
.sb-gift-bow { position: absolute; left: 50%; top: 0; width: 64px; height: 28px; margin-left: -32px; background: #1f4fd8; border-radius: 50% 50% 0 0; }
.sb-whatsapp { width: 48px; height: 48px; border-radius: 12px; background: #25d366; color: #fff; display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
.sb-nav { display: flex; flex-wrap: wrap; gap: 8px; padding: 16px; }
.sb-nav button { border: 1px solid #c7c7cc; background: #fff; border-radius: 999px; padding: 8px 14px; font-size: 15px; cursor: pointer; }
.sb-nav button.active { background: #0a7aff; color: #fff; border-color: #0a7aff; }
"#;

/// Back button plus centered title, as in every capture c13-c22.
#[component]
pub fn BackHeader(#[prop(into)] title: String) -> impl IntoView {
    view! {
        <div class="sb-back">
            <button class="sb-back-btn" aria-label="Back">"‹"</button>
            <div class="sb-back-title">{title}</div>
        </div>
    }
}

/// A white (light) or dark-grey (dark theme) rounded card.
#[component]
pub fn Card(children: Children) -> impl IntoView {
    view! { <div class="sb-card">{children()}</div> }
}

/// A grey section label above a card, e.g. "Cookies", "Mode".
#[component]
pub fn SectionLabel(#[prop(into)] text: String) -> impl IntoView {
    view! { <div class="sb-section">{text}</div> }
}

/// Grey footnote text under a card.
#[component]
pub fn Footnote(#[prop(into)] text: String) -> impl IntoView {
    view! { <div class="sb-footnote">{text}</div> }
}

/// iOS-style switch. Blue when on, grey when off. Flips on click.
#[component]
pub fn Toggle(
    #[prop(into)] label: String,
    #[prop(into)] initial: bool,
) -> impl IntoView {
    let (on, set_on) = signal(initial);
    view! {
        <div class="sb-row">
            <span class="sb-row-label">{label}</span>
            <button
                class="sb-toggle"
                class:on=move || on.get()
                role="switch"
                aria-checked=move || on.get().to_string()
                on:click=move |_| set_on.update(|v| *v = !*v)
            >
                <span class="sb-toggle-knob"></span>
            </button>
        </div>
    }
}

/// A row with a label on the left and a grey value plus chevron on the right.
#[component]
pub fn ValueRow(
    #[prop(into)] label: String,
    #[prop(into)] value: String,
) -> impl IntoView {
    view! {
        <div class="sb-row">
            <span class="sb-row-label">{label}</span>
            <span class="sb-row-value">{value}<span class="sb-chevron">"›"</span></span>
        </div>
    }
}

/// A pill-shaped filter button, e.g. "Gender", "Accent", "Tone".
#[component]
pub fn FilterPill(
    #[prop(into)] label: String,
    #[prop(into)] initial_active: bool,
) -> impl IntoView {
    let (active, set_active) = signal(initial_active);
    view! {
        <button
            class="sb-pill"
            class:active=move || active.get()
            on:click=move |_| set_active.update(|v| *v = !*v)
        >
            {label}<span>"⌄"</span>
        </button>
    }
}

/// A count row inside the Manage permissions card, e.g. "Connectors 18 ›".
#[component]
pub fn CountRow(#[prop(into)] label: String, count: u32) -> impl IntoView {
    view! {
        <div class="sb-row">
            <span class="sb-row-label">{label}</span>
            <span class="sb-row-value">{count}<span class="sb-chevron">"›"</span></span>
        </div>
    }
}
