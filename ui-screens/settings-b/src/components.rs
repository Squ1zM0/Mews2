//! Small self-contained building blocks for the Settings batch two screens.
//! These are local to this crate: the shared component set from the S5 UI
//! core agent may not exist yet, so nothing here imports it. The class names
//! match the CSS in `SETTINGS_B_CSS` below, which the root component renders
//! once inside a `<style>` element.

use leptos::prelude::*;

/// The full stylesheet for this crate's screens. Dark theme throughout
/// (F37): the screens render on the app shell's dark theme, so the
/// light defaults are gone; `.theme-dark` rules now match the defaults
/// and are kept for compatibility.
pub const SETTINGS_B_CSS: &str = r#"
.sb-screen { font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif; min-height: 100vh; background: #000; color: #fff; padding: 0 0 48px; display: flex; flex-direction: column; }
.sb-screen.theme-dark { background: #000; color: #fff; }
.sb-back { display: flex; align-items: center; gap: 12px; padding: 28px 20px 8px; }
.sb-back-btn, .sb-close-btn { width: 44px; height: 44px; border-radius: 50%; border: none; background: #2c2c2e; color: #fff; font-size: 28px; line-height: 1; cursor: pointer; box-shadow: 0 1px 4px rgba(0,0,0,.12); display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
.sb-close-btn { font-size: 22px; }
.theme-dark .sb-back-btn { background: #2c2c2e; color: #fff; }
.sb-back-title { flex: 1; text-align: center; font-size: 22px; font-weight: 700; }
.sb-card { background: #2c2c2e; border-radius: 24px; margin: 16px; padding: 4px 20px; box-shadow: 0 1px 3px rgba(0,0,0,.06); }
.theme-dark .sb-card { background: #2c2c2e; box-shadow: none; }
.sb-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 18px 0; font-size: 19px; }
.sb-row + .sb-row { border-top: 1px solid #3a3a3c; }
.theme-dark .sb-row + .sb-row { border-top-color: #3a3a3c; }
.sb-row-label { font-weight: 400; }
.sb-row-value { color: #8e8e93; display: flex; align-items: center; gap: 8px; }
.sb-chevron { color: #c7c7cc; font-size: 26px; line-height: 1; }
.sb-section { margin: 28px 20px 0; font-size: 17px; color: #98989d; }
.theme-dark .sb-section { color: #98989d; }
.sb-footnote { margin: 12px 20px 0; font-size: 16px; line-height: 1.4; color: #98989d; }
.theme-dark .sb-footnote { color: #98989d; }
/* Fix pass 13, #40: the local .sb-toggle is gone — screens use the
   shared mews2_shared::Toggle, whose .mews-toggle rules ride with
   ToggleStyles (63x28 track, #0064d4 ON, per the c16/c21 pixel
   measurement). */
.sb-pill { display: inline-flex; align-items: center; gap: 6px; border: 1px solid #3a3a3c; background: #2c2c2e; border-radius: 999px; padding: 10px 18px; font-size: 18px; cursor: pointer; color: #fff; }
.theme-dark .sb-pill { background: #2c2c2e; border-color: #3a3a3c; color: #fff; }
.sb-pill.active { border-color: #0a84ff; color: #0a84ff; }
.sb-filter { position: relative; display: inline-flex; }
.sb-filter-backdrop { position: fixed; inset: 0; z-index: 40; background: transparent; border: none; padding: 0; cursor: default; }
.sb-filter-menu { position: absolute; top: calc(100% + 8px); left: 0; z-index: 41; min-width: 180px; background: #2c2c2e; border: 1px solid #3a3a3c; border-radius: 16px; padding: 6px; box-shadow: 0 8px 24px rgba(0,0,0,.4); }
.sb-filter-option { display: flex; align-items: center; justify-content: space-between; gap: 16px; width: 100%; background: transparent; border: none; color: #fff; font-size: 18px; text-align: left; padding: 12px 14px; border-radius: 10px; cursor: pointer; }
.sb-filter-option:hover { background: #3a3a3c; }
.sb-filter-option.selected { color: #0a84ff; }
.sb-filter-option .sb-check { font-size: 20px; }
.sb-filter-option.selected .sb-check { color: #0a84ff; }
.sb-search { display: flex; align-items: center; gap: 10px; background: #2c2c2e; border-radius: 999px; margin: 16px; padding: 14px 20px; font-size: 19px; color: #8e8e93; box-shadow: 0 1px 3px rgba(0,0,0,.06); }
.sb-search input { border: none; outline: none; font-size: 19px; flex: 1; background: transparent; color: #fff; }
.sb-search input::placeholder { color: #b0b0b5; }
/* Fix pass 8: the empty state used to be flex:1 inside the 100vh
   .sb-screen, which starts below the assembly and batch navs, so its
   centre landed near the bottom of the viewport and the text read as
   pinned to the bottom. It is now a fixed 60vh band below the header,
   so the text sits in the visible area instead. */
.sb-empty { flex: none; min-height: 60vh; display: flex; align-items: center; justify-content: center; text-align: center; color: #98989d; font-size: 20px; line-height: 1.5; margin: 0 32px; }
.sb-center-title { text-align: center; font-size: 30px; font-weight: 700; margin: 24px 24px 0; }
.sb-center-sub { text-align: center; color: #98989d; font-size: 19px; margin: 16px 24px 0; }
.sb-danger { color: #d70015; }
.sb-red-card { color: #d70015; font-size: 19px; cursor: pointer; }
.sb-radio-title { font-size: 19px; }
.sb-radio-sub { font-size: 16px; color: #8e8e93; margin-top: 4px; line-height: 1.35; }
.sb-check { font-size: 26px; color: #fff; }
.theme-dark .sb-check { color: #fff; }
.sb-play { width: 40px; height: 40px; border: none; background: transparent; color: #fff; font-size: 26px; cursor: pointer; flex-shrink: 0; }
.theme-dark .sb-play { color: #fff; }
.sb-voice-name { font-size: 20px; font-weight: 600; }
.sb-voice-traits { font-size: 17px; color: #8e8e93; margin-top: 3px; }
.sb-theme-row { display: flex; flex-wrap: wrap; gap: 18px; padding: 20px; background: #2c2c2e; border-radius: 24px; margin: 16px; }
.sb-theme-circle { width: 72px; height: 72px; border-radius: 50%; flex-shrink: 0; border: 3px solid transparent; cursor: pointer; display: flex; align-items: center; justify-content: center; font-size: 14px; font-weight: 700; color: #555; }
.sb-theme-circle.selected { border-color: #a3a3ad; }
.sb-stepper { display: flex; align-items: center; gap: 10px; color: #8e8e93; }
.sb-stepper-btn { border: none; background: transparent; font-size: 26px; color: #8e8e93; cursor: pointer; padding: 6px 10px; }
.sb-mockup { width: 280px; margin: 24px auto 0; border: 3px solid #c9c9d1; border-radius: 36px; background: #fff; padding: 28px 20px 40px; }
/* Fix pass 13, #26: the dark avatar-background variant. The mockup
   is white by default; "Dark" turns it dark and keeps the active
   avatar name readable (the non-dark rules below still win for the
   default white mockup). */
.sb-mockup.dark-bg { background: #1c1c1e; }
.sb-mockup.dark-bg .duo-avatar-name { color: #8e8e93; }
.sb-mockup.dark-bg .duo-avatar.duo-active .duo-avatar-name { color: #fff; }
/* Fix pass 10: the mockup is a miniature of the chat header, so it shows
   the DuoAvatar pair at Small scale. The pair's own styles are dark-theme
   (light name text), so the names are re-coloured dark for the white
   mockup; the higher-specificity selectors win over the inline styles. */
.sb-mockup .duo-avatar-name { color: #8e8e93; }
.sb-mockup .duo-avatar.duo-active .duo-avatar-name { color: #111; }
.sb-mockup-avatar { width: 72px; height: 72px; border-radius: 50%; margin: 0 auto; background: #ececf1; display: flex; align-items: center; justify-content: center; font-size: 13px; color: #666; text-align: center; }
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

/// Back button plus centered title, as in every capture c13-c22, plus
/// an X close button at the right. The back arrow navigates to Main
/// via `on_navigate("main")` and the X closes via `on_close` when
/// provided (F34); without them the buttons are inert, as before.
#[component]
pub fn BackHeader(
    #[prop(into)] title: String,
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <div class="sb-back">
            <button
                class="sb-back-btn"
                aria-label="Back"
                on:click=move |_| {
                    if let Some(cb) = on_navigate {
                        cb.run("main");
                    }
                }
            >
                "‹"
            </button>
            <div class="sb-back-title">{title}</div>
            <button
                class="sb-close-btn"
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

/// iOS-style switch. Fix pass 13, #27/#40: this is the shared
/// `mews2_shared::Toggle`, backed by the shared persisted-toggle
/// store under `key`, so its state survives leaving the screen.
/// `key` is a stable storage key (one per toggle).
#[component]
pub fn Toggle(
    #[prop(into)] label: String,
    #[prop(into)] initial: bool,
    key: &'static str,
) -> impl IntoView {
    use mews2_shared::{Toggle as SharedToggle, ToggleStyles};
    let on = mews2_shared::persisted_bool(key, initial);
    view! {
        <div class="sb-row">
            <ToggleStyles />
            <span class="sb-row-label">{label}</span>
            <SharedToggle on=on />
        </div>
    }
}

/// A row with a label on the left and a grey value plus chevron on the right.
/// Fix pass 13, #15: with `on_click` the row is a tappable button
/// (the Voice row navigates to the Voice list); without it, a plain
/// div as before.
#[component]
pub fn ValueRow(
    #[prop(into)] label: String,
    #[prop(into)] value: String,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let inner = view! {
        <>
            <span class="sb-row-label">{label}</span>
            <span class="sb-row-value">{value}<span class="sb-chevron">"›"</span></span>
        </>
    };
    match on_click {
        Some(cb) => view! {
            <button
                type="button"
                class="sb-row"
                style="width:100%; text-align:left; background:transparent; border:none; cursor:pointer; padding-left:0; padding-right:0;"
                on:click=move |_| cb.run(())
            >
                {inner}
            </button>
        }
        .into_any(),
        None => view! { <div class="sb-row">{inner}</div> }.into_any(),
    }
}

/// Sample options for the Voice list filter pills (F46), drawn from the
/// trait lines in `data::VOICES` — nothing here is invented. "Any" means
/// no filter on that dimension.
pub const GENDER_OPTIONS: &[&str] = &["Any", "Feminine", "Masculine"];
pub const ACCENT_OPTIONS: &[&str] = &[
    "Any",
    "American",
    "British",
    "Southern American",
    "Kenyan",
    "Finnish",
];
pub const TONE_OPTIONS: &[&str] = &[
    "Any", "Clear", "Friendly", "Warm", "Gentle", "Soothing", "Deep", "Light",
];

/// A pill-shaped filter button, e.g. "Gender", "Accent", "Tone" (F46).
/// Tapping the pill opens an anchored dropdown with the dimension's
/// options; selecting one updates the pill label ("Gender: Feminine")
/// and closes the menu. The menu also closes on Escape and on backdrop
/// click. The pill reads blue while the menu is open or a non-"Any"
/// option is selected.
/// Fix pass 13, #15: selecting an option now also calls `on_select`
/// with the choice, so the Voice list filters for real.
#[component]
pub fn FilterPill(
    #[prop(into)] label: String,
    options: &'static [&'static str],
    #[prop(optional)] on_select: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (open, set_open) = signal(false);
    let (selected, set_selected) = signal("Any");
    view! {
        <div
            class="sb-filter"
            on:keydown=move |ev| {
                if ev.key() == "Escape" {
                    set_open.set(false);
                }
            }
        >
            <button
                class="sb-pill"
                class:active=move || open.get() || selected.get() != "Any"
                aria-haspopup="listbox"
                aria-expanded=move || open.get().to_string()
                on:click=move |_| set_open.update(|v| *v = !*v)
            >
                {move || {
                    let choice = selected.get();
                    if choice == "Any" {
                        label.clone()
                    } else {
                        format!("{label}: {choice}")
                    }
                }}
                <span>"⌄"</span>
            </button>
            {move || open.get().then(|| view! {
                <>
                    <button
                        class="sb-filter-backdrop"
                        aria-label="Close filter options"
                        tabindex="-1"
                        on:click=move |_| set_open.set(false)
                    ></button>
                    <div class="sb-filter-menu" role="listbox">
                        <For each=move || options.to_vec() key=|o| *o let:choice>
                            <button
                                class="sb-filter-option"
                                class:selected=move || selected.get() == choice
                                role="option"
                                aria-selected=move || (selected.get() == choice).to_string()
                                on:click=move |_| {
                                    set_selected.set(choice);
                                    set_open.set(false);
                                    if let Some(cb) = on_select {
                                        cb.run(choice);
                                    }
                                }
                            >
                                {choice}
                                {move || (selected.get() == choice).then(|| view! {
                                    <span class="sb-check">"✓"</span>
                                })}
                            </button>
                        </For>
                    </div>
                </>
            })}
        </div>
    }
}

/// A count row inside the Manage permissions card, e.g. "Connectors 18 ›".
/// Fix pass 13, #43: with `on_click` the row is a tappable button
/// that opens its manage screen; without it, a plain div as before.
#[component]
pub fn CountRow(
    #[prop(into)] label: String,
    count: u32,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let inner = view! {
        <>
            <span class="sb-row-label">{label}</span>
            <span class="sb-row-value">{count}<span class="sb-chevron">"›"</span></span>
        </>
    };
    match on_click {
        Some(cb) => view! {
            <button
                type="button"
                class="sb-row"
                style="width:100%; text-align:left; background:transparent; border:none; cursor:pointer; padding-left:0; padding-right:0;"
                on:click=move |_| cb.run(())
            >
                {inner}
            </button>
        }
        .into_any(),
        None => view! { <div class="sb-row">{inner}</div> }.into_any(),
    }
}
