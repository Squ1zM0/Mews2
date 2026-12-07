//! TabPill: the five-icon segmented pill on the status screen.
//! Captures c40-c44: icons in order list, shield, monitor, fingerprint,
//! envelope. The selected segment gets a lighter pill behind it.

use crate::status::StatusTab;
use leptos::prelude::*;

/// The status screen tab pill. `tab` holds the selected tab.
#[component]
pub fn TabPill(tab: RwSignal<StatusTab>) -> impl IntoView {
    view! {
        <div class="mews-tab-pill" role="tablist" aria-label="Status">
            <TabPillButton tab=tab value=StatusTab::Activity label="Activity">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h16M4 12h10M4 18h7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="20" cy="6" r="1.6" fill="currentColor"/><circle cx="18" cy="12" r="1.6" fill="currentColor"/><circle cx="15" cy="18" r="1.6" fill="currentColor"/></svg>
            </TabPillButton>
            <TabPillButton tab=tab value=StatusTab::Approvals label="Approvals">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l7 3v5c0 4.5-3 8.5-7 10-4-1.5-7-5.5-7-10V6l7-3z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/><path d="M9 12l2 2 4-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </TabPillButton>
            <TabPillButton tab=tab value=StatusTab::BrowserTasks label="Browser tasks">
                <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="4" width="18" height="12" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M9 20h6M12 16v4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
            </TabPillButton>
            <TabPillButton tab=tab value=StatusTab::Identity label="Identity">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6.5 6.5A8 8 0 0 1 12 4a8 8 0 0 1 8 8c0 2.5-.8 4.8-2 6.7M12 8a4 4 0 0 1 4 4c0 1.8-.4 3.5-1 5M12 8a4 4 0 0 0-4 4c0 2.2.6 4.3 1.6 6M4.5 10.5A8 8 0 0 0 4 12c0 3 .9 5.8 2.5 8M8.5 5.5A11 11 0 0 1 12 4.5M8 12a4 4 0 0 1 .5-2M15.5 5.8A11 11 0 0 1 20 12c0 1.6-.3 3.1-.8 4.5M12 12a2 2 0 0 1 2 2c0 1.5-.3 3-.9 4.3" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>
            </TabPillButton>
            <TabPillButton tab=tab value=StatusTab::Email label="Email">
                <svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="2"/><path d="M3 7l9 6 9-6" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg>
            </TabPillButton>
        </div>
    }
}

#[component]
fn TabPillButton(
    tab: RwSignal<StatusTab>,
    value: StatusTab,
    #[prop(into)] label: String,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="tab"
            aria-selected=move || (tab.get() == value).to_string()
            aria-label=label
            class="mews-tab-pill-button"
            class:selected=move || tab.get() == value
            on:click=move |_| tab.set(value)
        >
            {children()}
        </button>
    }
}
