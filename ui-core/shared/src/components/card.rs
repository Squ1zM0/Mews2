//! Card: a rounded content container. Used for the SOUL and MEMORY
//! cards in c43, the approval detail box in c47, and settings cards
//! in c3-c5.

use leptos::prelude::*;

/// A rounded card container.
#[component]
pub fn Card(#[prop(default = "")] class: &'static str, children: Children) -> impl IntoView {
    let cls = format!("mews-card {class}");
    view! { <div class=cls>{children()}</div> }
}
