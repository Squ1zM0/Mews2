//! Tab icons for the bottom navbar, drawn as inline SVG.
//!
//! Icons only, no labels, matching capture c1: Chat is a rounded speech
//! bubble, Feed a newspaper, Ideas a lightbulb, Goals a check in a square,
//! Library four shapes. All icons use `currentColor` so the button color
//! controls them, and a 24x24 viewBox with a 2px stroke.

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

    /// Accessible label for the tab button. The navbar shows icons only, so
    /// the label lives on `aria-label`, never as visible text.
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
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z" />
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
