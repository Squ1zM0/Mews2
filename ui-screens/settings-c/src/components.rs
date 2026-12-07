//! Small self-contained UI primitives for the settings-c batch.
//! These mirror the iOS dark-mode Muse captures c23-c28: dark sheet,
//! rounded cards, chevron rows, blue pills, iOS-style toggles.
//! Kept local to this crate because the shared component set from
//! the S5 UI core agent may not exist yet.

use leptos::prelude::*;

/// Colours taken from the dark-mode captures.
pub const BG: &str = "#000000";
pub const SHEET: &str = "#111111";
pub const CARD: &str = "#2c2c2e";
pub const CARD_SOFT: &str = "#262626";
pub const TEXT: &str = "#ffffff";
pub const MUTED: &str = "#8e8e93";
pub const BLUE: &str = "#0a84ff";
pub const GREEN: &str = "#30d158";
pub const DIVIDER: &str = "#38383a";

/// Top bar of a sub-screen: back chevron in a circle at left, centred
/// title, optional plus button in a circle at right (c23, c25).
/// Fix pass 13, #19: the back chevron runs `on_back` when provided.
/// Callers compute it as "settings-c root via `on_navigate`
/// (key "settings-top") when the app passes one, else `on_close" —
/// so the button never falls back to a no-op.
/// App wiring owed: pass `on_navigate=navigate_settings` to the
/// settings-c screens so Back lands on the Settings top screen rather
/// than leaving Settings. #44: the plus button calls `on_plus` when
/// provided; without it the button is inert, as before.
#[component]
pub fn ScreenHeader(
    title: &'static str,
    plus: bool,
    #[prop(optional)] on_back: Option<Callback<()>>,
    #[prop(optional)] on_plus: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <div style="display:flex; align-items:center; justify-content:space-between; padding:12px 16px 4px 16px;">
            <button
                style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; border:none; display:flex; align-items:center; justify-content:center; font-size:26px; color:#ffffff; cursor:pointer;"
                aria-label="Back"
                on:click=move |_| {
                    if let Some(cb) = on_back {
                        cb.run(());
                    }
                }
            >
                "‹"
            </button>
            <h1 style="margin:0; font-size:22px; font-weight:700; color:#ffffff; text-align:center;">{title}</h1>
            {if plus {
                view! {
                    <button
                        style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; border:none; display:flex; align-items:center; justify-content:center; font-size:28px; color:#ffffff; cursor:pointer;"
                        aria-label="Add"
                        on:click=move |_| {
                            if let Some(cb) = on_plus {
                                cb.run(());
                            }
                        }
                    >
                        "+"
                    </button>
                }.into_any()
            } else {
                view! { <span style="width:44px; height:44px;"></span> }.into_any()
            }}
        </div>
    }
}

/// One dark rounded card that groups rows (c23-c26).
#[component]
pub fn SectionCard(children: Children) -> impl IntoView {
    view! {
        <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; overflow:hidden;">
            {children()}
        </div>
    }
}

/// A plain list row: primary label, optional grey subtitle below it,
/// chevron at right. Used by the credentials store (c23).
/// Fix pass 13, #44: with `on_click` the row is a tappable button;
/// without it, a plain div as before.
#[component]
pub fn Row(
    label: &'static str,
    sub: Option<&'static str>,
    chevron: bool,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let inner = view! {
        <>
            <div>
                <div style="font-size:19px; color:#ffffff;">{label}</div>
                {if let Some(s) = sub {
                    view! { <div style="font-size:15px; color:#8e8e93; margin-top:2px;">{s}</div> }.into_any()
                } else {
                    view! { <span></span> }.into_any()
                }}
            </div>
            {if chevron {
                view! { <span style="font-size:22px; color:#8e8e93;">"›"</span> }.into_any()
            } else {
                view! { <span></span> }.into_any()
            }}
        </>
    };
    match on_click {
        Some(cb) => view! {
            <button
                type="button"
                style="display:flex; align-items:center; justify-content:space-between; width:100%; padding:18px 20px; border:none; border-bottom:1px solid #38383a; background:transparent; cursor:pointer; text-align:left;"
                on:click=move |_| cb.run(())
            >
                {inner}
            </button>
        }
        .into_any(),
        None => view! {
            <div style="display:flex; align-items:center; justify-content:space-between; padding:18px 20px; border-bottom:1px solid #38383a;">
                {inner}
            </div>
        }
        .into_any(),
    }
}

/// One SVG line icon for a Settings row (F8/F9): 24x24 viewBox,
/// `currentColor`, 2px stroke, same style as the header icons in
/// `ui-core/shell/src/icons.rs` and the same key set as settings-a,
/// so the dark Settings-top variant uses the same icons as Main.
#[component]
pub fn SettingsCIcon(name: &'static str) -> impl IntoView {
    match name {
        "connectors" => view! {
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="3" y="3" width="7" height="7" />
                <rect x="14" y="3" width="7" height="7" />
                <rect x="14" y="14" width="7" height="7" />
                <rect x="3" y="14" width="7" height="7" />
            </svg>
        }
        .into_any(),
        "devices" => view! {
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="5" y="2" width="14" height="20" rx="2" ry="2" />
                <line x1="12" y1="18" x2="12.01" y2="18" />
            </svg>
        }
        .into_any(),
        "wallet" => view! {
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="1" y="4" width="22" height="16" rx="2" ry="2" />
                <line x1="1" y1="10" x2="23" y2="10" />
            </svg>
        }
        .into_any(),
        "credentials" => view! {
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 2l-2 2m-7.61 7.61a5.5 5.5 0 1 1-7.778 7.778 5.5 5.5 0 0 1 7.777-7.777zm0 0L15.5 7.5m0 0l3 3L22 7l-3-3m-3.5 3.5L19 4" />
            </svg>
        }
        .into_any(),
        "permissions" => view! {
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
            </svg>
        }
        .into_any(),
        "messaging" => view! {
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z" />
            </svg>
        }
        .into_any(),
        "notifications" => view! {
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" />
                <path d="M13.73 21a2 2 0 0 1-3.46 0" />
            </svg>
        }
        .into_any(),
        _ => view! { <span></span> }.into_any(),
    }
}

/// A list row with an SVG line icon at left and a chevron at right.
/// Used by the Settings top screen (c26). `icon` is a `SettingsCIcon`
/// key. Tapping navigates to `destination` via `on_navigate` when both
/// are provided (F33); without them the row is inert, as before.
#[component]
pub fn IconRow(
    icon: &'static str,
    label: &'static str,
    #[prop(optional)] destination: Option<&'static str>,
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    view! {
        <button
            style="display:flex; align-items:center; width:100%; background:transparent; border:none; border-bottom:1px solid #38383a; padding:16px 20px; cursor:pointer; text-align:left;"
            on:click=move |_| {
                if let (Some(cb), Some(dest)) = (on_navigate, destination) {
                    cb.run(dest);
                }
            }
        >
            <span style="width:34px; height:28px; margin-right:10px; display:flex; align-items:center; justify-content:center; color:#ffffff; flex-shrink:0;">
                <span style="width:24px; height:24px; display:flex;"><SettingsCIcon name=icon /></span>
            </span>
            <span style="flex:1; font-size:19px; color:#ffffff;">{label}</span>
            <span style="font-size:22px; color:#8e8e93;">"›"</span>
        </button>
    }
}

/// Blue pill button, full width (Continue on c27).
/// Fix pass 13, #46: `label` is a plain String now so the Upgrade
/// footer can show the selected plan, and `on_click` runs on tap.
#[component]
pub fn BluePill(
    #[prop(into)] label: String,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <button
            style="width:100%; background:#0a84ff; color:#ffffff; border:none; border-radius:999px; padding:16px 0; font-size:19px; font-weight:600; cursor:pointer;"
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

/// Dark grey pill button, full width (Buy more tokens on c27, Deny style).
#[component]
pub fn DarkPill(
    #[prop(into)] label: String,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <button
            style="width:100%; background:#2c2c2e; color:#ffffff; border:none; border-radius:999px; padding:16px 0; font-size:19px; font-weight:600; cursor:pointer;"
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

/// iOS-style toggle. Fix pass 13, #27/#40: this is the shared
/// `mews2_shared::Toggle`, backed by the shared persisted-toggle
/// store under `key`, so its state survives leaving the screen. ON is
/// the capture blue #0064D4 (c16/c21 pixel measurement) at the capture
/// size 63x28 — the old green #30d158 is gone. (The green dot on the
/// Devices screen is an "Active" indicator, not a toggle, and stays
/// green.) `initial` is its starting position when nothing is stored.
#[component]
pub fn Toggle(initial: bool, key: &'static str) -> impl IntoView {
    use mews2_shared::{Toggle as SharedToggle, ToggleStyles};
    let on = mews2_shared::persisted_bool(key, initial);
    view! {
        <>
            <ToggleStyles />
            <SharedToggle on=on />
        </>
    }
}

/// Blue progress bar like the plan usage bars on c26.
#[component]
pub fn ProgressBar(pct: u8) -> impl IntoView {
    view! {
        <div style="height:8px; border-radius:999px; background:#38383a; overflow:hidden; margin-top:10px;">
            <div style=format!("height:100%; width:{}%; background:#0a84ff; border-radius:999px;", pct)></div>
        </div>
    }
}

/// Grey section label above a card (This device, Developer mode on c25).
#[component]
pub fn SectionLabel(label: &'static str) -> impl IntoView {
    view! {
        <div style="padding:20px 20px 0 20px; font-size:16px; color:#8e8e93;">{label}</div>
    }
}

/// Small grey explainer text under a card (c25 developer mode note).
#[component]
pub fn Explainer(text: &'static str) -> impl IntoView {
    view! {
        <div style="padding:10px 22px 0 22px; font-size:16px; line-height:1.4; color:#8e8e93;">{text}</div>
    }
}

/// Segmented two-option toggle pill (Power / Maximum on c27).
/// `selected` is 0 for the left option, 1 for the right.
#[component]
pub fn Segmented(left: &'static str, right: &'static str) -> impl IntoView {
    let (selected, set_selected) = signal(0u8);
    view! {
        <div style="display:flex; background:#2c2c2e; border-radius:999px; padding:4px; margin:16px;">
            <button
                style=move || {
                    if selected.get() == 0 {
                        "flex:1; background:#3a3a3c; color:#ffffff; border:none; border-radius:999px; padding:12px 0; font-size:18px; font-weight:600; cursor:pointer;"
                    } else {
                        "flex:1; background:transparent; color:#8e8e93; border:none; border-radius:999px; padding:12px 0; font-size:18px; font-weight:600; cursor:pointer;"
                    }
                }
                on:click=move |_| set_selected.set(0)
            >{left}</button>
            <button
                style=move || {
                    if selected.get() == 1 {
                        "flex:1; background:#3a3a3c; color:#ffffff; border:none; border-radius:999px; padding:12px 0; font-size:18px; font-weight:600; cursor:pointer;"
                    } else {
                        "flex:1; background:transparent; color:#8e8e93; border:none; border-radius:999px; padding:12px 0; font-size:18px; font-weight:600; cursor:pointer;"
                    }
                }
                on:click=move |_| set_selected.set(1)
            >{right}</button>
        </div>
    }
}

// Snake-case aliases for the PascalCase components above. Leptos 0.7
// defines components in PascalCase and the view! macro resolves a tag
// like <Row /> to the PascalCase identifier, so the screens import the
// PascalCase names; these aliases keep the snake_case spellings the
// screens originally imported working too.
pub use self::BluePill as blue_pill;
pub use self::DarkPill as dark_pill;
pub use self::Explainer as explainer;
pub use self::IconRow as icon_row;
pub use self::SettingsCIcon as settings_c_icon;
pub use self::ProgressBar as progress_bar;
pub use self::Row as row;
pub use self::ScreenHeader as screen_header;
pub use self::SectionCard as section_card;
pub use self::SectionLabel as section_label;
pub use self::Segmented as segmented;
pub use self::Toggle as toggle;
