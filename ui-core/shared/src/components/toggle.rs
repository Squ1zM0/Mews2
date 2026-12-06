//! Toggle: the iOS-style blue switch. Seen ON in c4 (Notifications),
//! c9 (Help improve our AI models), c16 (Live avatar, Background
//! calling), and OFF in c15 (Require Face ID).

use leptos::prelude::*;

/// A switch. `on` is the current state; `on_change` fires with the new state.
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
