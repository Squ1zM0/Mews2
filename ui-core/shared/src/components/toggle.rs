//! Toggle: the iOS-style switch. Seen ON in c4 (Notifications),
//! c9 (Help improve our AI models), c16 (Live avatar, Background
//! calling), and OFF in c15 (Require Face ID).
//!
//! Fix pass 13, #40: this is the ONE shared toggle. Settings-a/b/c
//! all point at it now (their local re-implementations are gone).
//! Capture size, measured by pixel scan of the flat blue fill in c16
//! (both toggles) and c21 (one toggle) — identical 189x84 px at 3x in
//! all three, i.e. a 63x28 pt track with a 24 pt round knob. That is
//! neither the 51x31 iOS standard nor the 56x34 the code used before;
//! the measured capture geometry wins. Capture ON blue, sampled from
//! the dominant flat fill in the same scans: #0064D4 (rgb 0,100,212),
//! not the #0a84ff the code used before and not settings-c's green
//! #30d158. OFF track is #636366. The ON thumb in the captures reads
//! as a wide white pill (possibly a mid-animation stretch); the knob
//! here stays the standard round 24 pt thumb and that difference is
//! flagged in fp13 doc 03-settings-status.md.
//!
//! The `.mews-toggle` CSS lives in `ToggleStyles` below so any crate
//! that renders this toggle can include the rules with one component
//! (the Status screen's `StatusStyles` carries the same rules inline
//! for its own standalone render).

use leptos::prelude::*;

/// The shared toggle stylesheet. Render once per screen that uses
/// `Toggle` (harmless if rendered more than once).
#[component]
pub fn ToggleStyles() -> impl IntoView {
    view! {
        <style>
            ".mews-toggle{width:63px;height:28px;border-radius:999px;background:#636366;position:relative;flex:none;transition:background .15s;border:none;padding:0;cursor:pointer}
            .mews-toggle.on{background:#0064d4}
            .mews-toggle-knob{position:absolute;top:2px;left:2px;width:24px;height:24px;border-radius:50%;background:#fff;transition:left .15s;box-shadow:0 2px 6px rgba(0,0,0,.4)}
            .mews-toggle.on .mews-toggle-knob{left:37px}
            "
        </style>
    }
}

/// A switch. `on` is the current state; `on_change` fires with the new state.
/// Pair with `persisted_bool` (in `crate::persisted`) for a toggle
/// that survives leaving the screen.
#[component]
pub fn Toggle(
    on: RwSignal<bool>,
    #[prop(optional)] on_change: Option<Callback<bool>>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="switch"
            aria-checked=move || on.get().to_string()
            class="mews-toggle"
            class:on=move || on.get()
            on:click=move |_| {
                let next = !on.get();
                on.set(next);
                if let Some(cb) = on_change {
                    cb.run(next);
                }
            }
        >
            <span class="mews-toggle-knob"></span>
        </button>
    }
}
