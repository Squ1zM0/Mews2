//! ListRow: one row of a settings-style list. Icon tile left, title,
//! optional subtitle and meta line, optional chevron right.
//! Seen across c3-c5, c40 (activity rows), c41 (approval rows).
//!
//! Fix pass 13, #50: rows with a chevron are tappable — `on_click`
//! (no-op default) renders the row as a `<button>` when provided.
//! Icons are consistent SVG line icons now: `icon` is a key
//! ("activity", "space", "browser"); the old letter "S", globe emoji
//! and glyph mix is gone. An unknown non-empty key still renders as
//! text inside the tile, so existing callers degrade instead of
//! breaking.

use leptos::prelude::*;

/// One SVG line icon for a list row, 24x24 viewBox, `currentColor`,
/// 2px stroke — the same line-icon language as the Settings rows.
#[component]
fn RowIcon(kind: &'static str) -> impl IntoView {
    match kind {
        // Scheduled task / activity: list with checkmarks.
        "activity" => view! {
            <svg viewBox="0 0 24 24" width="28" height="28" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M9 6h11M9 12h11M9 18h11" />
                <path d="M4 6l1 1 2-2M4 12l1 1 2-2M4 18l1 1 2-2" />
            </svg>
        }
        .into_any(),
        // A space share: four squares (was the letter "S").
        "space" => view! {
            <svg viewBox="0 0 24 24" width="28" height="28" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="3" y="3" width="7" height="7" rx="1" />
                <rect x="14" y="3" width="7" height="7" rx="1" />
                <rect x="14" y="14" width="7" height="7" rx="1" />
                <rect x="3" y="14" width="7" height="7" rx="1" />
            </svg>
        }
        .into_any(),
        // Browser / globe (was the globe emoji).
        "browser" => view! {
            <svg viewBox="0 0 24 24" width="28" height="28" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="10" />
                <line x1="2" y1="12" x2="22" y2="12" />
                <path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" />
            </svg>
        }
        .into_any(),
        _ => view! { <span>{kind}</span> }.into_any(),
    }
}

/// One list row. `icon` is an icon key (see `RowIcon`).
/// With `on_click` the row renders as a button and taps run it;
/// without it the row is a plain div, as before.
#[component]
pub fn ListRow(
    #[prop(into)] title: String,
    #[prop(default = String::new(), into)] subtitle: String,
    #[prop(default = String::new(), into)] meta: String,
    #[prop(default = String::new(), into)] icon: String,
    #[prop(default = false)] chevron: bool,
    #[prop(default = false)] danger: bool,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let icon_key: &'static str = match icon.as_str() {
        "activity" => "activity",
        "space" => "space",
        "browser" => "browser",
        _ => "",
    };
    let icon_text = icon.clone();
    let inner = view! {
        <span class="mews-list-row" class:danger=danger style="width:100%;">
            {(!icon_text.is_empty()).then(|| view! {
                <span class="mews-list-row-icon">
                    {if icon_key.is_empty() {
                        view! { <span>{icon_text}</span> }.into_any()
                    } else {
                        view! { <RowIcon kind=icon_key /> }.into_any()
                    }}
                </span>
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
        </span>
    };
    match on_click {
        Some(cb) => view! {
            <button
                type="button"
                style="display:block; width:100%; text-align:left; padding:0; background:transparent; border:none; cursor:pointer;"
                on:click=move |_| cb.run(())
            >
                {inner}
            </button>
        }
        .into_any(),
        None => inner.into_any(),
    }
}
