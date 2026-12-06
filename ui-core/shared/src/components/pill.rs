//! Pill: the fully rounded container used for buttons, the tab bar,
//! the composer, and the selected tab segment. Captures c1, c40-c44.

use leptos::prelude::*;

/// A rounded pill. `class` adds extra classes; `on_click` is optional.
#[component]
pub fn Pill(
    #[prop(default = "")] class: &'static str,
    #[prop(optional)] on_click: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let cls = format!("mews-pill {class}");
    match on_click {
        Some(cb) => view! {
            <button type="button" class=cls on:click=move |_| cb.run(())>
                {children()}
            </button>
        }
        .into_any(),
        None => view! { <div class=cls>{children()}</div> }.into_any(),
    }
}
