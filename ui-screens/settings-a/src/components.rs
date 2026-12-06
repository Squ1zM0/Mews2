//! Small shared components for the Settings screens (captures c3-c12).
//! Self-contained: the shared UI-core component set may not exist yet,
//! so this batch defines its own pill, toggle, and row components.

use leptos::prelude::*;

/// A light-mode sheet: rounded top, X close button at the top right.
#[component]
pub fn Sheet(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="sheet">
            <button class="sheet-close" aria-label="Close">"✕"</button>
            <h1 class="sheet-title">{title}</h1>
            {children()}
        </section>
    }
}

/// Sub-sheet header with a back arrow in a white circle and a centered title.
#[component]
pub fn BackHeader(title: &'static str) -> impl IntoView {
    view! {
        <header class="back-header">
            <button class="back-circle" aria-label="Back">"←"</button>
            <h1 class="back-title">{title}</h1>
            <span class="back-spacer"></span>
        </header>
    }
}

/// One white rounded card grouping rows or content.
#[component]
pub fn Card(children: Children) -> impl IntoView {
    view! { <div class="card">{children()}</div> }
}

/// One settings row: icon glyph left, label, chevron right.
/// `detail` is the optional grey text shown under the label.
#[component]
pub fn SettingsRow(
    icon: &'static str,
    label: &'static str,
    #[prop(optional)] detail: Option<&'static str>,
    #[prop(optional)] danger: bool,
) -> impl IntoView {
    let label_class = if danger { "row-label danger" } else { "row-label" };
    view! {
        <button class="settings-row">
            <span class="row-icon" aria-hidden="true">{icon}</span>
            <span class="row-text">
                <span class=label_class>{label}</span>
                {detail.map(|d| view! { <span class="row-detail">{d}</span> })}
            </span>
            <span class="row-chevron" aria-hidden="true">"›"</span>
        </button>
    }
}

/// A row that opens an external page: external-link arrow instead of a chevron.
#[component]
pub fn ExternalRow(label: &'static str) -> impl IntoView {
    view! {
        <button class="settings-row">
            <span class="row-text">
                <span class="row-label">{label}</span>
            </span>
            <span class="row-external" aria-hidden="true">"↗"</span>
        </button>
    }
}

/// A row with a blue toggle on the right. The toggle is interactive
/// (local signal) but its state is display-only: nothing is persisted.
#[component]
pub fn ToggleRow(
    label: &'static str,
    #[prop(optional)] detail: Option<&'static str>,
    initial: bool,
) -> impl IntoView {
    let (on, set_on) = signal(initial);
    view! {
        <div class="settings-row toggle-row">
            <span class="row-text">
                <span class="row-label">{label}</span>
                {detail.map(|d| view! { <span class="row-detail">{d}</span> })}
            </span>
            <button
                class="toggle"
                class:on=move || on.get()
                aria-label=label
                on:click=move |_| set_on.update(|v| *v = !*v)
            >
                <span class="toggle-knob"></span>
            </button>
        </div>
    }
}

/// Full-width pill button. `kind` is "blue", "light-blue", or "grey".
#[component]
pub fn PillButton(label: &'static str, kind: &'static str) -> impl IntoView {
    let class = format!("pill-button pill-{kind}");
    view! { <button class=class>{label}</button> }
}

/// Blue progress bar, `percent` from 0 to 100.
#[component]
pub fn ProgressBar(percent: u8) -> impl IntoView {
    let width = format!("width: {percent}%");
    view! {
        <div class="progress-track" role="progressbar" aria-valuenow=percent>
            <div class="progress-fill" style=width></div>
        </div>
    }
}

/// Small grey section label, e.g. "Your account".
#[component]
pub fn SectionLabel(text: &'static str) -> impl IntoView {
    view! { <p class="section-label">{text}</p> }
}
