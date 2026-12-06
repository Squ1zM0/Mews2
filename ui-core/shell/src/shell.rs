//! App shell: full-height column with a scrollable content area above the
//! bottom navbar. The shell owns the active tab signal and hands it to the
//! navbar; screens behind the tabs are supplied as children.

use crate::icons::Tab;
use crate::navbar::BottomNavbar;
use leptos::prelude::*;

/// App shell. `active` starts on Chat and changes only through the navbar.
/// Children render in the scrollable content area above the navbar.
#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    let (active, set_active) = signal(Tab::Chat);
    let on_select = Callback::new(move |tab: Tab| set_active.set(tab));

    view! {
        <div class="mews2-shell">
            <main class="mews2-content">{children()}</main>
            <BottomNavbar active=active on_select=on_select />
        </div>
    }
}
