//! Small shared components for the Settings screens (captures c3-c12).
//! Self-contained: the shared UI-core component set may not exist yet,
//! so this batch defines its own pill, toggle, and row components.

use leptos::prelude::*;

/// A dark-mode sheet: rounded top, X close button at the top right.
/// The X calls `on_close` when provided (F34); without it the button
/// is inert, as before.
#[component]
pub fn Sheet(
    title: &'static str,
    #[prop(optional)] on_close: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="sheet">
            <button
                class="sheet-close"
                aria-label="Close"
                on:click=move |_| {
                    if let Some(cb) = on_close {
                        cb.run(());
                    }
                }
            >
                "✕"
            </button>
            <h1 class="sheet-title">{title}</h1>
            {children()}
        </section>
    }
}

/// Sub-sheet header with a back arrow in a circle and a centered title.
/// The back arrow navigates to Main via `on_navigate("main")` when
/// provided (F32/F33); without it the button is inert, as before.
#[component]
pub fn BackHeader(
    title: &'static str,
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    view! {
        <header class="back-header">
            <button
                class="back-circle"
                aria-label="Back"
                on:click=move |_| {
                    if let Some(cb) = on_navigate {
                        cb.run("main");
                    }
                }
            >
                "←"
            </button>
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

/// One SVG line icon for a Settings row (F8/F9): 24x24 viewBox,
/// `currentColor`, 2px stroke, same style as the header icons in
/// `ui-core/shell/src/icons.rs`. `name` is the icon key; "M" renders
/// the Meta initial as text, "" renders nothing.
#[component]
pub fn SettingsIcon(name: &'static str) -> impl IntoView {
    match name {
        "connectors" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="3" y="3" width="7" height="7" />
                <rect x="14" y="3" width="7" height="7" />
                <rect x="14" y="14" width="7" height="7" />
                <rect x="3" y="14" width="7" height="7" />
            </svg>
        }
        .into_any(),
        "devices" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="5" y="2" width="14" height="20" rx="2" ry="2" />
                <line x1="12" y1="18" x2="12.01" y2="18" />
            </svg>
        }
        .into_any(),
        "wallet" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="1" y="4" width="22" height="16" rx="2" ry="2" />
                <line x1="1" y1="10" x2="23" y2="10" />
            </svg>
        }
        .into_any(),
        "credentials" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 2l-2 2m-7.61 7.61a5.5 5.5 0 1 1-7.778 7.778 5.5 5.5 0 0 1 7.777-7.777zm0 0L15.5 7.5m0 0l3 3L22 7l-3-3m-3.5 3.5L19 4" />
            </svg>
        }
        .into_any(),
        "permissions" | "legal" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
            </svg>
        }
        .into_any(),
        "messaging" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z" />
            </svg>
        }
        .into_any(),
        "notifications" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" />
                <path d="M13.73 21a2 2 0 0 1-3.46 0" />
            </svg>
        }
        .into_any(),
        "appearance" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="5" />
                <line x1="12" y1="1" x2="12" y2="3" />
                <line x1="12" y1="21" x2="12" y2="23" />
                <line x1="4.22" y1="4.22" x2="5.64" y2="5.64" />
                <line x1="18.36" y1="18.36" x2="19.78" y2="19.78" />
                <line x1="1" y1="12" x2="3" y2="12" />
                <line x1="21" y1="12" x2="23" y2="12" />
                <line x1="4.22" y1="19.78" x2="5.64" y2="18.36" />
                <line x1="18.36" y1="5.64" x2="19.78" y2="4.22" />
            </svg>
        }
        .into_any(),
        "browser" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="10" />
                <line x1="2" y1="12" x2="22" y2="12" />
                <path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" />
            </svg>
        }
        .into_any(),
        "voice" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92z" />
            </svg>
        }
        .into_any(),
        "applock" | "data" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="3" y="11" width="18" height="11" rx="2" ry="2" />
                <path d="M7 11V7a5 5 0 0 1 10 0v4" />
            </svg>
        }
        .into_any(),
        "alarms" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="10" />
                <polyline points="12 6 12 12 16 14" />
            </svg>
        }
        .into_any(),
        "redeem" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="20 12 20 22 4 22 4 12" />
                <rect x="2" y="7" width="20" height="5" />
                <line x1="12" y1="22" x2="12" y2="7" />
                <path d="M12 7H7.5a2.5 2.5 0 0 1 0-5C11 2 12 7 12 7z" />
                <path d="M12 7h4.5a2.5 2.5 0 0 0 0-5C13 2 12 7 12 7z" />
            </svg>
        }
        .into_any(),
        "report" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="10" />
                <line x1="12" y1="8" x2="12" y2="12" />
                <line x1="12" y1="16" x2="12.01" y2="16" />
            </svg>
        }
        .into_any(),
        "help" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="10" />
                <path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3" />
                <line x1="12" y1="17" x2="12.01" y2="17" />
            </svg>
        }
        .into_any(),
        "feedback" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M4 4h16c1.1 0 2 .9 2 2v12c0 1.1-.9 2-2 2H4c-1.1 0-2-.9-2-2V6c0-1.1.9-2 2-2z" />
                <polyline points="22,6 12,13 2,6" />
            </svg>
        }
        .into_any(),
        "archive" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <polyline points="21 8 21 21 3 21 3 8" />
                <rect x="1" y="3" width="22" height="5" />
                <line x1="10" y1="12" x2="14" y2="12" />
            </svg>
        }
        .into_any(),
        "upload" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                <polyline points="17 8 12 3 7 8" />
                <line x1="12" y1="3" x2="12" y2="15" />
            </svg>
        }
        .into_any(),
        "download" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
                <polyline points="7 10 12 15 17 10" />
                <line x1="12" y1="15" x2="12" y2="3" />
            </svg>
        }
        .into_any(),
        "M" => view! { <span class="row-initial">"M"</span> }.into_any(),
        _ => view! { <span></span> }.into_any(),
    }
}

/// One settings row: icon left, label, chevron right.
/// `detail` is the optional grey text shown under the label.
/// `icon` is a `SettingsIcon` key (SVG line icon, F8/F9).
/// Tapping the row navigates to `destination` via `on_navigate` when
/// both are provided (F33); `on_click` runs instead when provided
/// (e.g. the download-data row opens its dialog, F35). With neither,
/// the row is inert, as before.
#[component]
pub fn SettingsRow(
    icon: &'static str,
    label: &'static str,
    #[prop(optional)] detail: Option<&'static str>,
    #[prop(optional)] danger: bool,
    #[prop(optional)] destination: Option<&'static str>,
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let label_class = if danger { "row-label danger" } else { "row-label" };
    view! {
        <button
            class="settings-row"
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.run(());
                } else if let (Some(cb), Some(dest)) = (on_navigate, destination) {
                    cb.run(dest);
                }
            }
        >
            <span class="row-icon" aria-hidden="true">
                <SettingsIcon name=icon />
            </span>
            <span class="row-text">
                <span class=label_class>{label}</span>
                {detail.map(|d| view! { <span class="row-detail">{d}</span> })}
            </span>
            <span class="row-chevron" aria-hidden="true">"›"</span>
        </button>
    }
}

/// A row that opens an external page: external-link arrow instead of a chevron.
/// `on_click` runs on tap when provided; without it the row is inert.
/// Fix pass 13, #48: no destination exists in the code or data for any
/// Help Center / Learn more / policy row, so no call site wires this
/// yet — the prop exists so the app can wire a real URL later without
/// changing this component. Do NOT invent a URL here.
#[component]
pub fn ExternalRow(
    label: &'static str,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <button
            class="settings-row"
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.run(());
                }
            }
        >
            <span class="row-text">
                <span class="row-label">{label}</span>
            </span>
            <span class="row-external" aria-hidden="true">"↗"</span>
        </button>
    }
}

/// A row with a toggle on the right. Fix pass 13, #27/#40: the toggle
/// is the shared `mews2_shared::Toggle`, backed by the shared
/// persisted-toggle store, so its state survives leaving the screen.
/// `persist_key` overrides the storage key; by default the label is
/// the key (labels are unique per screen in this batch).
#[component]
pub fn ToggleRow(
    label: &'static str,
    #[prop(optional)] detail: Option<&'static str>,
    initial: bool,
    #[prop(optional)] persist_key: Option<&'static str>,
) -> impl IntoView {
    use mews2_shared::{Toggle, ToggleStyles};
    let on = mews2_shared::persisted_bool(persist_key.unwrap_or(label), initial);
    view! {
        <div class="settings-row toggle-row">
            <ToggleStyles />
            <span class="row-text">
                <span class="row-label">{label}</span>
                {detail.map(|d| view! { <span class="row-detail">{d}</span> })}
            </span>
            <Toggle on=on />
        </div>
    }
}

/// Full-width pill button. `kind` is "blue", "light-blue", or "grey".
/// `on_click` runs on tap when provided; without it the button is
/// inert, as before.
#[component]
pub fn PillButton(
    label: &'static str,
    kind: &'static str,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let class = format!("pill-button pill-{kind}");
    view! {
        <button
            class=class
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.run(());
                }
            }
        >
            {label}
        </button>
    }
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
