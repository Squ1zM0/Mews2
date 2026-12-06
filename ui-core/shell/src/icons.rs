//! Tab icons for the bottom navbar, drawn as inline SVG.
//!
//! Labels are rendered under the icons by the navbar; this module only
//! draws the glyphs. Chat is a squared speech bubble with a pronounced
//! bottom-left tail: the round bubble read as a bell at 24px. Feed a
//! newspaper, Ideas a lightbulb, Goals a check in a square, Library four
//! shapes. All icons use `currentColor` so the button color controls
//! them, and a 24x24 viewBox with a 2px stroke.

use leptos::prelude::*;

/// The five tabs, in navbar order. Chat is first and cannot be moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Chat,
    Feed,
    Ideas,
    Goals,
    Library,
}

impl Tab {
    /// All tabs, in navbar order.
    pub const ALL: [Tab; 5] = [Tab::Chat, Tab::Feed, Tab::Ideas, Tab::Goals, Tab::Library];

    /// Label for the tab button. The navbar shows it as visible text
    /// under the icon (F3) and also sets it as `aria-label`.
    pub fn label(self) -> &'static str {
        match self {
            Tab::Chat => "Chat",
            Tab::Feed => "Feed",
            Tab::Ideas => "Ideas",
            Tab::Goals => "Goals",
            Tab::Library => "Library",
        }
    }
}

/// One navbar icon, as inline SVG. `currentColor` stroke, 24x24 viewBox.
#[component]
pub fn TabIcon(tab: Tab) -> impl IntoView {
    match tab {
        Tab::Chat => view! {
            // Squared speech bubble with a pronounced bottom-left tail:
            // reads as a speech bubble, not a bell, at 24px (F6).
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
            </svg>
        }
        .into_any(),
        Tab::Feed => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M4 22h16a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2H8a2 2 0 0 0-2 2v16a2 2 0 0 1-2 2Zm0 0a2 2 0 0 1-2-2V4" />
                <path d="M18 14h-8" />
                <path d="M15 18h-5" />
                <path d="M10 6h8v4h-8V6z" />
            </svg>
        }
        .into_any(),
        Tab::Ideas => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M9 18h6" />
                <path d="M10 22h4" />
                <path d="M12 2a7 7 0 0 0-4 12.7c.6.5 1 1.4 1 2.3h6c0-.9.4-1.8 1-2.3A7 7 0 0 0 12 2z" />
            </svg>
        }
        .into_any(),
        Tab::Goals => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="3" y="3" width="18" height="18" rx="4" />
                <path d="m8.5 12.2 2.4 2.4 4.8-5" />
            </svg>
        }
        .into_any(),
        Tab::Library => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="7.5" cy="7.5" r="2.5" />
                <path d="M14.5 5.2 18 8.7 14.5 12.2 11 8.7Z" />
                <rect x="4" y="14" width="7" height="7" rx="1.5" />
                <circle cx="16.5" cy="17.5" r="3.5" />
            </svg>
        }
        .into_any(),
    }
}
