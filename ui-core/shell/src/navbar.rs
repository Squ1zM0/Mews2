//! Bottom navbar: a dark pill bar with five SVG icons and text labels.
//!
//! From capture c1 (Muse iOS chat, Dec 5 2026): the bar sits at the bottom of
//! the screen, Chat first and selected with a lighter dark pill behind it,
//! then Feed, Ideas, Goals, Library. Chat cannot be moved or removed.
//! This is the app's only bottom nav: the shell SVG set is the single nav
//! icon set (F6/F7). The duplicate fixed TabBar in ui-screens/tabs is
//! removed by a separate fix pass; this navbar is the one that stays.

use crate::icons::{Tab, TabIcon};
use leptos::prelude::*;

/// The bottom navbar. `active` is the selected tab; `on_select` fires when
/// the user taps a tab. Each button shows its SVG icon with a visible text
/// label underneath (F3); the tab name is also on `aria-label`.
#[component]
pub fn BottomNavbar(active: ReadSignal<Tab>, on_select: Callback<Tab>) -> impl IntoView {
    view! {
        <nav class="mews2-navbar" aria-label="Main tabs">
            {Tab::ALL
                .into_iter()
                .map(|tab| {
                    let is_active = move || active.get() == tab;
                    let label = tab.label();
                    view! {
                        <button
                            type="button"
                            class="mews2-nav-button"
                            aria-label=label
                            aria-current=move || is_active().then_some("page")
                            on:click=move |_| on_select.run(tab)
                        >
                            <TabIcon tab=tab />
                            <span class="mews2-nav-label">{label}</span>
                        </button>
                    }
                })
                .collect::<Vec<_>>()}
        </nav>
    }
}
