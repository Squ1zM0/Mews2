//! ListRow: one row of a settings-style list. Icon tile left, title,
//! optional subtitle and meta line, optional chevron right.
//! Seen across c3-c5, c40 (activity rows), c41 (approval rows).

use leptos::prelude::*;

/// One list row. `icon` is an inline SVG fragment or short glyph text,
/// rendered inside the rounded icon tile.
#[component]
pub fn ListRow(
    #[prop(into)] title: String,
    #[prop(default = String::new(), into)] subtitle: String,
    #[prop(default = String::new(), into)] meta: String,
    #[prop(default = String::new(), into)] icon: String,
    #[prop(default = false)] chevron: bool,
    #[prop(default = false)] danger: bool,
) -> impl IntoView {
    view! {
        <div class="mews-list-row" class:danger=danger>
            {(!icon.is_empty()).then(|| view! {
                <span class="mews-list-row-icon">{icon}</span>
            })}
            <span class="mews-list-row-text">
                <span class="mews-list-row-title">{title}</span>
                {(!subtitle.is_empty()).then(|| view! {
                    <span class="mews-list-row-subtitle">{subtitle}</span>
                })}
                {(!meta.is_empty()).then(|| view! {
                    <span class="mews-list-row-meta">{meta}</span>
                })}
            </span>
            {chevron.then(|| view! { <span class="mews-list-row-chevron">"›"</span> })}
        </div>
    }
}
