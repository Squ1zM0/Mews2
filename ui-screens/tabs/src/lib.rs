//! Mews2 F4: Library, Goals, and Ideas tabs.
//!
//! Leptos CSR components cloned from the Muse iOS captures c29-c34
//! (Muse v18.3.0, iPhone 17 Pro, Dec 5, 2026). See UI-SHAPE.xml entries
//! c29-c34 and MASTER.xml section ui_capture for the source of truth.
//!
//! Self-contained: every small component this tab set needs lives here,
//! because the shared component set from the S5 UI core agent may not
//! exist yet. When it does, these local components can be swapped for
//! the shared ones without changing the tab components' public API.
//!
//! Dark theme only, matching the captures. Settings follows the system
//! theme in Muse, but c29-c34 are all dark; light mode is out of scope
//! for this crate.

use leptos::ev;
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};
use wasm_bindgen::JsCast;

// ---------------------------------------------------------------------------
// Small browser helpers, self-contained in this crate (fix pass 13).
// ---------------------------------------------------------------------------

/// localStorage handle, if the browser exposes one.
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// Fire-and-forget timeout. Used for frame-level stand-ins for async
/// work (the brief Library loading flash while the HTTP layer is still
/// function phase). If there is no window, nothing is scheduled.
fn run_after_ms(ms: i32, f: impl FnOnce() + 'static) {
    if let Some(window) = web_sys::window() {
        let closure = wasm_bindgen::closure::Closure::once(f);
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            closure.as_ref().unchecked_ref(),
            ms,
        );
        closure.forget();
    }
}

// ---------------------------------------------------------------------------
// Sample data, taken from captures c29-c34. These are the items visible in
// Freddy's live screenshots, used here as the clone's seed data.
// ---------------------------------------------------------------------------

/// One tile in the Library Files 3-column grid.
/// Fix pass 13, #16: `title`/`subtitle` are owned so Rename can edit
/// them locally, and `pinned` is local state so Pin/Unpin can reorder
/// the grid (pinned first).
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryFile {
    pub id: &'static str,
    pub title: String,
    pub subtitle: String,
    pub kind: LibraryFileKind,
    pub pinned: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LibraryFileKind {
    /// Dark card with connector rows (the Featured card in c29).
    Featured,
    /// Light plan / diagram thumbnail.
    Plan,
    /// Flashcard with a big word and a small translation.
    Flashcard,
    /// Dark app screenshot thumbnail.
    Screenshot,
}

pub fn sample_library_files() -> Vec<LibraryFile> {
    vec![
        LibraryFile {
            id: "featured",
            title: "Featured".to_string(),
            subtitle: "Google Calendar, Finances (Plaid), Messenger".to_string(),
            kind: LibraryFileKind::Featured,
            pinned: false,
        },
        LibraryFile {
            id: "booth-front",
            title: "Vocal Recording Booth".to_string(),
            subtitle: "Front elevation".to_string(),
            kind: LibraryFileKind::Plan,
            pinned: false,
        },
        LibraryFile {
            id: "booth-top",
            title: "Vocal Recording Booth".to_string(),
            subtitle: "Top view plan".to_string(),
            kind: LibraryFileKind::Plan,
            pinned: false,
        },
        LibraryFile {
            id: "unistrut-back",
            title: "Unistrut".to_string(),
            subtitle: "Back / web face".to_string(),
            kind: LibraryFileKind::Plan,
            pinned: false,
        },
        LibraryFile {
            id: "unistrut-slot",
            title: "Unistrut".to_string(),
            subtitle: "Open slot face".to_string(),
            kind: LibraryFileKind::Plan,
            pinned: false,
        },
        LibraryFile {
            id: "flash-nosotros",
            title: "Nosotros comemos juntos".to_string(),
            subtitle: "We eat together".to_string(),
            kind: LibraryFileKind::Flashcard,
            pinned: false,
        },
        LibraryFile {
            id: "flash-perro",
            title: "el perro".to_string(),
            subtitle: "dog".to_string(),
            kind: LibraryFileKind::Flashcard,
            pinned: false,
        },
        LibraryFile {
            id: "flash-casa",
            title: "la casa".to_string(),
            subtitle: "house".to_string(),
            kind: LibraryFileKind::Flashcard,
            pinned: false,
        },
        LibraryFile {
            id: "flash-arbol",
            title: "el árbol".to_string(),
            subtitle: "tree".to_string(),
            kind: LibraryFileKind::Flashcard,
            pinned: false,
        },
        LibraryFile {
            id: "vpt",
            title: "Voice Project Tracker".to_string(),
            subtitle: "Audition for Rowan Prince Carbone".to_string(),
            kind: LibraryFileKind::Screenshot,
            pinned: false,
        },
    ]
}

/// One goal row, as shown in c33.
/// Fix pass 13, #18: `id`/`title`/`subtitle` are owned so goals created
/// in the tab and goals renamed in place can live in the same list as the
/// samples, and so the list can be persisted to localStorage.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub done: bool,
}

pub fn sample_goals() -> Vec<Goal> {
    vec![
        Goal {
            id: "hayden-birthday".to_string(),
            title: "Hayden Harwood birthday wish".to_string(),
            subtitle: "Hayden's birthday is tomorrow, December 6 at 9:00 AM.".to_string(),
            done: false,
        },
        Goal {
            id: "greatest-era".to_string(),
            title: "The Greatest Era in History auditions".to_string(),
            subtitle: "Seven unpaid guard/bandit auditions remain open with the \
                       deadline extended to December 31.".to_string(),
            done: false,
        },
        Goal {
            id: "orion".to_string(),
            title: "Orion (Trials of the Forgotten) audition".to_string(),
            subtitle: "Orion carded as Interested, due Sunday, January 3, 2027 \
                       at 5 PM MST; recording obligation set, awaiting recording.".to_string(),
            done: false,
        },
        Goal {
            id: "house-framing".to_string(),
            title: "Two-story house framing model".to_string(),
            subtitle: "Shadow fixed and labels snap flat in Top and Low Iso; \
                       Front view phone check and Mews2 share approval still pending.".to_string(),
            done: false,
        },
    ]
}

/// Goal categories shown under "Create a goal" in c32/c33.
pub const GOAL_CATEGORIES: &[&str] = &[
    "Health",
    "Relationships",
    "Finance",
    "Career",
    "Interests",
    "Productivity",
    "Something else",
];

/// One idea card, as shown in c34.
#[derive(Clone, Debug, PartialEq)]
pub struct Idea {
    pub id: &'static str,
    /// Icon key for the row's SVG line icon (F8): "package" | "star" |
    /// "folder" | "mail". Rendered by `IdeaIcon`, never as emoji.
    pub icon: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

pub fn sample_ideas() -> Vec<Idea> {
    vec![
        Idea {
            id: "etsy-shipping",
            icon: "package",
            title: "I can draft your Etsy holiday shipping notice",
            body: "From the 2026 USPS Christmas cutoffs, so your buyers know \
                   the last day to order.",
        },
        Idea {
            id: "13th-ball",
            icon: "star",
            title: "Card your agreed 13th Ball elderly role",
            body: "Linked to Kell. $3 a line, $75 minimum.",
        },
        Idea {
            id: "file-agent",
            icon: "folder",
            title: "Get your stalled file agent filing again",
            body: "Restart the stalled file agent and clear the eight pending \
                   _Trash recreates.",
        },
        Idea {
            id: "accutrol-newsletter",
            icon: "mail",
            title: "Set up Accutrol's free newsletter sender",
            body: "A free sender for the monthly Accutrol newsletter.",
        },
    ]
}

// ---------------------------------------------------------------------------
// Styles. One <style> block, rendered by <TabsStyles/>, so the crate is
// self-contained and needs no external CSS file.
// ---------------------------------------------------------------------------

/// Renders the stylesheet for every component in this crate.
#[component]
pub fn TabsStyles() -> impl IntoView {
    view! {
        <style>
            ".mews2-tabs{--bg:#000;--surface:#1c1c1e;--surface2:#2c2c2e;--text:#fff;--muted:#8e8e93;--green:#30d158;--blue:#0a84ff;background:var(--bg);color:var(--text);font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;padding:0 16px 48px;box-sizing:border-box}
            .mews2-tabs *{box-sizing:border-box}
            .mews2-header{display:flex;align-items:flex-start;justify-content:space-between;padding:12px 0 8px}
            .mews2-icon-btn{width:48px;height:48px;border-radius:50%;background:var(--surface);border:1px solid #333;color:var(--text);font-size:22px;display:flex;align-items:center;justify-content:center;cursor:pointer}
            .mews2-avatar-wrap{display:flex;flex-direction:column;align-items:center;gap:0}
            .mews2-avatar{width:96px;height:96px;border-radius:50%;background:linear-gradient(135deg,#3a3a3c,#636366);display:flex;align-items:center;justify-content:center;font-size:44px;border:1px solid #333}
            .mews2-avatar-name{margin-top:-14px;background:var(--surface);border:1px solid #333;border-radius:999px;padding:6px 18px;font-size:17px;font-weight:600}
            .mews2-folder-pill{display:flex;align-items:center;gap:10px;background:var(--surface);border:1px solid #333;border-radius:999px;padding:14px 22px;font-size:19px;font-weight:600}
            .mews2-toggle{display:flex;background:var(--surface);border-radius:999px;padding:4px;margin:16px 0;overflow:hidden}
            .mews2-toggle button{flex:1;border:0;background:transparent;color:var(--text);font-size:19px;font-weight:600;padding:12px 0;border-radius:999px;cursor:pointer}
            .mews2-toggle button[aria-pressed='true']{background:var(--surface2);box-shadow:inset 0 -3px 0 var(--blue)}
            .mews2-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(110px,1fr));gap:8px;background:#000}
            .mews2-tile-wrap{position:relative}
            .mews2-tile-menu-btn{position:absolute;top:8px;right:8px;width:28px;height:28px;border-radius:50%;background:rgba(0,0,0,.45);border:0;color:#fff;font-size:18px;cursor:pointer;display:flex;align-items:center;justify-content:center;z-index:2}
            .mews2-tile-menu{position:absolute;top:40px;right:8px;z-index:6;min-width:170px;background:var(--surface2);border:1px solid #444;border-radius:14px;padding:6px;box-shadow:0 8px 24px rgba(0,0,0,.5)}
            .mews2-tile-menu button{display:block;width:100%;background:transparent;border:0;color:var(--text);font-size:16px;padding:10px 12px;border-radius:8px;cursor:pointer;text-align:left}
            .mews2-tile-menu button:hover{background:#3a3a3c}
            .mews2-tile-menu button.danger{color:#ff453a}
            .mews2-pin-badge{position:absolute;top:8px;left:8px;font-size:14px;z-index:2}
            .mews2-tile-note{font-size:13px;color:var(--muted);line-height:1.35;margin-top:6px;display:flex;gap:6px;align-items:flex-start}
            .mews2-tile-note button{background:transparent;border:0;color:var(--muted);cursor:pointer;font-size:14px;padding:0;flex:none}
            .mews2-dialog-backdrop{position:fixed;inset:0;background:rgba(0,0,0,.55);z-index:30}
            .mews2-dialog-card{position:fixed;z-index:31;left:50%;top:50%;transform:translate(-50%,-50%);width:min(420px,calc(100vw - 32px));background:var(--surface);border:1px solid #333;border-radius:20px;padding:20px}
            .mews2-dialog-title{font-size:20px;font-weight:700;margin:0 0 8px}
            .mews2-dialog-body{font-size:16px;color:var(--muted);line-height:1.45;margin:0 0 16px}
            .mews2-dialog-actions{display:flex;gap:12px}
            .mews2-btn{flex:1;border:0;border-radius:999px;padding:14px 0;font-size:18px;cursor:pointer;background:var(--surface2);color:var(--text)}
            .mews2-btn-primary{background:var(--blue);color:#fff}
            .mews2-btn-danger{background:transparent;color:#ff453a}
            .mews2-text-input{width:100%;box-sizing:border-box;background:var(--surface2);border:1px solid #333;border-radius:12px;color:var(--text);font-size:18px;padding:12px 14px;font-family:inherit;margin-bottom:16px}
            .mews2-dismiss-bar{display:flex;align-items:center;gap:12px;background:var(--surface);border:1px solid #333;border-radius:14px;padding:12px 16px;font-size:17px;margin:12px 0}
            .mews2-dismiss-bar button{margin-left:auto;background:transparent;border:0;color:var(--blue);font-size:17px;font-weight:600;cursor:pointer}
            .mews2-create-form{background:var(--surface);border:1px solid #333;border-radius:20px;padding:16px;margin:12px 0}
            .mews2-create-form-title{font-size:18px;font-weight:700;margin-bottom:12px}
            .mews2-lets-do-it{display:inline-flex;align-items:center;gap:8px;background:var(--blue);color:#fff;border:0;border-radius:999px;padding:14px 22px;font-size:19px;font-weight:600;cursor:pointer;margin-top:20px}
            .mews2-tile{min-height:150px;background:var(--surface);border-radius:12px;overflow:hidden;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:16px 12px;gap:6px}
            .mews2-tile-icon{width:24px;height:24px;flex:none}
            .mews2-tile-icon svg{width:24px;height:24px;display:block}
            .mews2-tile-plan{background:#f5f5f7;color:#111}
            .mews2-tile-flash{background:#fff;color:#1d3fbf}
            .mews2-tile-shot{background:#1c1c1e;color:#a1a1a6}
            .mews2-tile-title{font-size:15px;font-weight:700;line-height:1.2}
            .mews2-tile-sub{font-size:12px;color:var(--muted)}
            .mews2-tile-plan .mews2-tile-sub,.mews2-tile-flash .mews2-tile-sub{color:#555}
            .mews2-empty-state{text-align:center;padding:56px 16px}
            .mews2-empty-title{font-size:20px;font-weight:700}
            .mews2-empty-sub{font-size:16px;color:var(--muted);line-height:1.4;margin-top:8px}
            .mews2-spinner-wrap{flex:1;display:flex;align-items:center;justify-content:center;min-height:50vh}
            .mews2-heading{font-size:34px;font-weight:700;margin:24px 0 8px}
            .mews2-tracking{display:flex;align-items:center;gap:10px;color:var(--green);font-size:20px;font-weight:600;margin:12px 0 20px}
            .mews2-tracking .dot{width:12px;height:12px;border-radius:50%;background:var(--green)}
            .mews2-goal-row{display:flex;gap:14px;padding:16px 0;border-bottom:1px solid #1c1c1e;align-items:center}
            .mews2-checkbox{width:28px;height:28px;min-width:28px;border-radius:8px;border:2px solid #555;background:transparent;cursor:pointer;display:flex;align-items:center;justify-content:center;color:var(--text);font-size:18px;margin-top:2px}
            .mews2-checkbox[aria-checked='true']{background:var(--green);border-color:var(--green);color:#000}
            .mews2-goal-body{flex:1}
            .mews2-goal-title{font-size:19px;font-weight:600;line-height:1.3}
            .mews2-goal-sub{font-size:16px;color:var(--muted);line-height:1.4;margin-top:4px}
            .mews2-dots{border:0;background:transparent;color:var(--muted);font-size:22px;cursor:pointer;padding:0 4px;align-self:center;flex:none}
            .mews2-show-more{display:flex;align-items:center;gap:12px;color:var(--muted);font-size:18px;padding:18px 0;background:transparent;border:0;cursor:pointer}
            .mews2-create-title{font-size:22px;font-weight:700;margin:24px 0 6px}
            .mews2-create-sub{font-size:17px;color:var(--muted);line-height:1.45}
            .mews2-cat-row{display:flex;align-items:center;gap:14px;padding:16px 0;font-size:19px}
            .mews2-cat-icon{width:20px;height:20px;min-width:20px;border-radius:50%;border:2px solid var(--muted);display:inline-block;flex:none}
            .mews2-cat-plus{margin-left:auto;border:0;background:transparent;color:var(--muted);font-size:26px;cursor:pointer}
            .mews2-filter-backdrop{position:fixed;inset:0;background:rgba(0,0,0,.55);z-index:10}
            .mews2-filter-card{position:relative;z-index:11;margin:8px 0 12px auto;width:min(420px,100%);background:var(--surface);border:1px solid #333;border-radius:24px;padding:8px 20px}
            .mews2-filter-row{display:flex;align-items:center;gap:12px;width:100%;background:transparent;border:0;color:var(--text);font-size:19px;padding:16px 0;cursor:pointer;text-align:left}
            .mews2-filter-row .check{width:24px;color:var(--text)}
            .mews2-filter-row .radio{width:24px;height:24px;border-radius:50%;border:2px solid var(--muted);display:inline-block}
            .mews2-filter-row[aria-checked='true'] .radio{border-color:var(--text);background:radial-gradient(circle,var(--text) 0 6px,transparent 7px)}
            .mews2-filter-grey{color:var(--muted)}
            .mews2-filter-div{height:1px;background:#333;margin:4px 0}
            .mews2-idea-card{display:flex;gap:14px;padding:18px 0;border-bottom:1px solid #1c1c1e;align-items:flex-start;cursor:pointer}
            .mews2-idea-emoji{flex:none;line-height:1.2}
            .mews2-idea-emoji svg{width:30px;height:30px;display:block}
            .mews2-idea-title{font-size:19px;font-weight:700;line-height:1.3}
            .mews2-idea-body{font-size:16px;color:var(--muted);line-height:1.4;margin-top:4px}
            .mews2-drawer-backdrop{position:fixed;inset:0;background:rgba(0,0,0,.55);z-index:20}
            .mews2-drawer{position:fixed;top:0;left:0;bottom:0;width:min(320px,85vw);background:var(--surface);border-right:1px solid #333;z-index:21;padding:16px;display:flex;flex-direction:column;gap:4px}
            .mews2-drawer-head{display:flex;align-items:center;justify-content:space-between}
            .mews2-drawer-title{font-size:20px;font-weight:700;padding:8px 12px}
            .mews2-drawer-item{display:flex;align-items:center;width:100%;background:transparent;border:0;color:var(--text);font-size:18px;padding:14px 12px;border-radius:12px;cursor:pointer;text-align:left}
            .mews2-drawer-item:hover{background:var(--surface2)}
            /* Fix pass 8: while the drawer is open the bottom navbar is
               hidden, matching the Muse side-panel capture (no bottom nav
               visible while the panel is open). The drawer unmounts on
               close, so the rule stops matching and the nav returns. */
            .mews2-shell:has(.mews2-drawer) .mews2-navbar{display:none}
            .mews2-detail-back{display:flex;align-items:center;gap:8px;background:transparent;border:0;color:var(--blue);font-size:18px;padding:12px 0;cursor:pointer}
            .mews2-detail-title{font-size:26px;font-weight:700;line-height:1.3;margin:12px 0 8px}
            .mews2-detail-body{font-size:17px;color:var(--muted);line-height:1.5}
            "
        </style>
    }
}

// ---------------------------------------------------------------------------
// Small shared components (local to this crate).
// ---------------------------------------------------------------------------

/// Slide-in navigation drawer opened by the header hamburger (F43).
/// Frame only: the items list the app's destinations. Tapping one runs
/// `on_navigate` with the destination key ("chat", "feed", "ideas",
/// "goals", "library", "settings", "status") when the caller supplies
/// it, then closes the drawer; with no callback it only closes, which
/// is the standalone-demo behaviour. Navigation itself is owned by the
/// app shell, which maps the keys to screens.
#[component]
fn NavDrawer(
    on_close: Callback<()>,
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            on_close.run(());
        }
    });
    on_cleanup(move || handle.remove());
    let navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = move |_| on_close.run(());
    let items = [
        ("Chat", "chat"),
        ("Feed", "feed"),
        ("Ideas", "ideas"),
        ("Goals", "goals"),
        ("Library", "library"),
        ("Settings", "settings"),
        ("Status", "status"),
    ];
    view! {
        <div class="mews2-drawer-backdrop" on:click=close></div>
        <div class="mews2-drawer" role="dialog" aria-label="Menu">
            <div class="mews2-drawer-head">
                <span class="mews2-drawer-title">"Menu"</span>
                <button
                    type="button"
                    class="mews2-icon-btn"
                    aria-label="Close menu"
                    on:click=close
                >
                    "✕"
                </button>
            </div>
            {items
                .iter()
                .map(|(label, key)| {
                    let label = *label;
                    let key = *key;
                    view! {
                        <button
                            type="button"
                            class="mews2-drawer-item"
                            on:click=move |_| {
                                navigate.run(key);
                                on_close.run(());
                            }
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// A small options menu (F44): backdrop + an in-flow card capped at
/// 420px, same pattern as the Goals filter menu. Closes on Escape, on
/// backdrop click, and on picking an item. Fix pass 13, #35: picking an
/// item also runs `on_select` with the row label, so menu rows can
/// navigate or act instead of only closing; with no callback the menu
/// only closes, as before.
#[component]
fn OptionsMenu(
    items: Vec<String>,
    on_close: Callback<()>,
    #[prop(optional)] on_select: Option<Callback<String>>,
) -> impl IntoView {
    let handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            on_close.run(());
        }
    });
    on_cleanup(move || handle.remove());
    let on_select = on_select.unwrap_or_else(|| Callback::new(|_| {}));
    let close = move |_| on_close.run(());
    view! {
        <div class="mews2-filter-backdrop" on:click=close></div>
        <div class="mews2-filter-card" role="menu" aria-label="Options">
            {items
                .into_iter()
                .map(|label| {
                    let display = label.clone();
                    view! {
                        <button
                            type="button"
                            class="mews2-filter-row"
                            role="menuitem"
                            on:click=move |_| {
                                on_select.run(label.clone());
                                on_close.run(());
                            }
                        >
                            {display}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// Header for the tab screens: hamburger left, Cobalt avatar and name
/// centered, three-dots right. Matches c30, c31, c33, c34.
/// `on_navigate` is forwarded to the drawer; see `NavDrawer`.
/// Fix pass 13, #29: `folder_pill` renders the "📁 System Files" pill
/// above the avatar (Library only). #35: the ⋯ menu rows navigate via
/// `on_navigate` ("Settings" and "Status"); "About this tab" opens a
/// local dialog with `about_text` instead of only closing.
#[component]
pub fn TabHeader(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] folder_pill: Option<&'static str>,
    #[prop(optional)] about_text: Option<&'static str>,
) -> impl IntoView {
    let (drawer_open, set_drawer_open) = signal(false);
    let (menu_open, set_menu_open) = signal(false);
    let (about_open, set_about_open) = signal(false);
    // Leptos 0.8 optional Option props take the inner value at the call
    // site, so unwrap once here and forward the plain callback.
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let about_text = about_text.unwrap_or("This tab is part of Mews2.");
    view! {
        <header class="mews2-header">
            <button
                type="button"
                class="mews2-icon-btn"
                aria-label="Menu"
                on:click=move |_| set_drawer_open.set(true)
            >
                "☰"
            </button>
            <div class="mews2-avatar-wrap">
                {move || {
                    match folder_pill {
                        Some(pill) => {
                            view! { <div class="mews2-folder-pill">{pill}</div> }.into_any()
                        }
                        None => view! { <div></div> }.into_any(),
                    }
                }}
                <div class="mews2-avatar" aria-label="Cobalt avatar">"🧑‍🚀"</div>
                <div class="mews2-avatar-name">"Cobalt"</div>
            </div>
            <button
                type="button"
                class="mews2-icon-btn"
                aria-label="More options"
                on:click=move |_| set_menu_open.set(true)
            >
                "⋯"
            </button>
        </header>
        {move || {
            if drawer_open.get() {
                view! {
                    <NavDrawer
                        on_close=Callback::new(move |_| set_drawer_open.set(false))
                        on_navigate=on_navigate
                    />
                }
                    .into_any()
            } else {
                view! { <div></div> }.into_any()
            }
        }}
        {move || {
            if menu_open.get() {
                view! {
                    <OptionsMenu
                        items=vec![
                            "Settings".to_string(),
                            "Status".to_string(),
                            "About this tab".to_string(),
                        ]
                        on_close=Callback::new(move |_| set_menu_open.set(false))
                        on_select=Callback::new(move |label: String| match label.as_str() {
                            "Settings" => on_navigate.run("settings"),
                            "Status" => on_navigate.run("status"),
                            "About this tab" => set_about_open.set(true),
                            _ => {}
                        })
                    />
                }
                    .into_any()
            } else {
                view! { <div></div> }.into_any()
            }
        }}
        {move || {
            if about_open.get() {
                view! {
                    <div>
                        <div
                            class="mews2-dialog-backdrop"
                            on:click=move |_| set_about_open.set(false)
                        ></div>
                        <div
                            class="mews2-dialog-card"
                            role="dialog"
                            aria-label="About this tab"
                        >
                            <h2 class="mews2-dialog-title">"About this tab"</h2>
                            <p class="mews2-dialog-body">{about_text}</p>
                            <div class="mews2-dialog-actions">
                                <button
                                    type="button"
                                    class="mews2-btn mews2-btn-primary"
                                    on:click=move |_| set_about_open.set(false)
                                >
                                    "Close"
                                </button>
                            </div>
                        </div>
                    </div>
                }
                    .into_any()
            } else {
                view! { <div></div> }.into_any()
            }
        }}
    }
}

/// The Files / Media toggle pill. The selected side gets the lighter pill,
/// matching c29-c31.
#[component]
pub fn FilesMediaToggle(
    /// true for Files, false for Media.
    files_selected: ReadSignal<bool>,
    set_files_selected: WriteSignal<bool>,
) -> impl IntoView {
    view! {
        <div class="mews2-toggle" role="tablist" aria-label="Library view">
            <button
                type="button"
                role="tab"
                aria-pressed=move || files_selected.get()
                on:click=move |_| set_files_selected.set(true)
            >
                "Files"
            </button>
            <button
                type="button"
                role="tab"
                aria-pressed=move || !files_selected.get()
                on:click=move |_| set_files_selected.set(false)
            >
                "Media"
            </button>
        </div>
    }
}

// ---------------------------------------------------------------------------
// Library tab (c29, c30, c31).
// ---------------------------------------------------------------------------

/// One tile of the Files grid, with a simple line-glyph file-type icon
/// (F29). Generic glyphs only; no brand logos or thumbnails (D6).
fn file_kind_icon(kind: &LibraryFileKind) -> impl IntoView {
    let glyph = match kind {
        LibraryFileKind::Featured => view! {
            <svg
                viewBox="0 0 24 24"
                width="24"
                height="24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <rect x="3" y="3" width="7" height="7" rx="1" />
                <rect x="14" y="3" width="7" height="7" rx="1" />
                <rect x="3" y="14" width="7" height="7" rx="1" />
                <rect x="14" y="14" width="7" height="7" rx="1" />
            </svg>
        }
            .into_any(),
        LibraryFileKind::Plan => view! {
            <svg
                viewBox="0 0 24 24"
                width="24"
                height="24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <rect x="3" y="3" width="18" height="18" rx="1" />
                <path d="M9 3v18" />
                <path d="M3 12h6" />
            </svg>
        }
            .into_any(),
        LibraryFileKind::Flashcard => view! {
            <svg
                viewBox="0 0 24 24"
                width="24"
                height="24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <rect x="3" y="5" width="18" height="14" rx="2" />
                <path d="M7 10h6" />
                <path d="M7 14h4" />
            </svg>
        }
            .into_any(),
        LibraryFileKind::Screenshot => view! {
            <svg
                viewBox="0 0 24 24"
                width="24"
                height="24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <rect x="3" y="4" width="18" height="16" rx="2" />
                <circle cx="9" cy="10" r="1.6" />
                <path d="M4 18l5-5 3 3 4-4 4 4" />
            </svg>
        }
            .into_any(),
    };
    view! { <div class="mews2-tile-icon">{glyph}</div> }
}

/// 12 dark placeholder tiles, 3 columns x 4 rows, per c30 (fix pass 13,
/// #55). Uses the shared `.mews-skeleton` ghost class from
/// ui/app/style.css; no "No media yet" text. An empty Media view is a
/// loading look, not an empty state: the tiles stand in for media that
/// has not arrived yet.
fn media_skeleton_grid() -> impl IntoView {
    view! {
        <div class="mews2-grid">
            {(0..12)
                .map(|_| {
                    view! { <div class="mews-skeleton" style="height: 64px;"></div> }
                })
                .collect_view()}
        </div>
    }
}

/// One tile of the Files grid, with a simple line-glyph file-type icon
/// (F29). Generic glyphs only; no brand logos or thumbnails (D6).
/// Fix pass 13, #16: a ⋮ button on each tile opens a per-item menu —
/// Pin/Unpin, Share, Download, Rename, Delete (UI-MEANING library).
/// Pin/Unpin reorders the grid (pinned first, with a 📌 badge) and
/// Rename edits the title, both locally in the `files` list. Delete
/// asks first, then removes the tile locally. Share and Download are
/// backend-gated — no file bytes and no share target exist yet — so the
/// rows exist and the tap gives frame feedback (menu closes, an honest
/// note appears on the tile), but nothing is faked as shared or
/// downloaded.
#[component]
fn LibraryTile(file: LibraryFile, files: RwSignal<Vec<LibraryFile>>) -> impl IntoView {
    let (menu_open, set_menu_open) = signal(false);
    let (rename_open, set_rename_open) = signal(false);
    let (rename_draft, set_rename_draft) = signal(String::new());
    let (confirm_delete, set_confirm_delete) = signal(false);
    let (gated_note, set_gated_note) = signal::<Option<&'static str>>(None);
    let id = file.id;
    let class = match file.kind {
        LibraryFileKind::Featured => "mews2-tile",
        LibraryFileKind::Plan => "mews2-tile mews2-tile-plan",
        LibraryFileKind::Flashcard => "mews2-tile mews2-tile-flash",
        LibraryFileKind::Screenshot => "mews2-tile mews2-tile-shot",
    };
    let icon = file_kind_icon(&file.kind);
    let title_now = move || {
        files
            .get()
            .into_iter()
            .find(|f| f.id == id)
            .map(|f| f.title)
            .unwrap_or_default()
    };
    let pinned_now = move || {
        files
            .get()
            .into_iter()
            .find(|f| f.id == id)
            .map(|f| f.pinned)
            .unwrap_or(false)
    };
    view! {
        <div class="mews2-tile-wrap">
            <div class=class>
                {move || {
                    if pinned_now() {
                        view! { <span class="mews2-pin-badge">"📌"</span> }.into_any()
                    } else {
                        view! { <span></span> }.into_any()
                    }
                }}
                {icon}
                <div class="mews2-tile-title">{move || title_now()}</div>
                <div class="mews2-tile-sub">{file.subtitle}</div>
            </div>
            <button
                type="button"
                class="mews2-tile-menu-btn"
                aria-label=format!("Options for {}", file.title)
                on:click=move |_| set_menu_open.update(|m| *m = !*m)
            >
                "⋮"
            </button>
            {move || {
                if menu_open.get() {
                    view! {
                        <div class="mews2-tile-menu" role="menu">
                            <button
                                type="button"
                                role="menuitem"
                                on:click=move |_| {
                                    files
                                        .update(|list| {
                                            if let Some(f) = list.iter_mut().find(|f| f.id == id) {
                                                f.pinned = !f.pinned;
                                            }
                                        });
                                    set_menu_open.set(false);
                                }
                            >
                                {move || if pinned_now() { "Unpin" } else { "Pin" }}
                            </button>
                            <button
                                type="button"
                                role="menuitem"
                                on:click=move |_| {
                                    set_gated_note.set(Some("share"));
                                    set_menu_open.set(false);
                                }
                            >
                                "Share"
                            </button>
                            <button
                                type="button"
                                role="menuitem"
                                on:click=move |_| {
                                    set_gated_note.set(Some("download"));
                                    set_menu_open.set(false);
                                }
                            >
                                "Download"
                            </button>
                            <button
                                type="button"
                                role="menuitem"
                                on:click=move |_| {
                                    set_rename_draft.set(title_now());
                                    set_rename_open.set(true);
                                    set_menu_open.set(false);
                                }
                            >
                                "Rename"
                            </button>
                            <button
                                type="button"
                                role="menuitem"
                                class="danger"
                                on:click=move |_| {
                                    set_confirm_delete.set(true);
                                    set_menu_open.set(false);
                                }
                            >
                                "Delete"
                            </button>
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            {move || {
                match gated_note.get() {
                    Some("share") => {
                        view! {
                            <div class="mews2-tile-note">
                                <span>
                                    "Sharing needs a share target from the backend — not available yet."
                                </span>
                                <button
                                    type="button"
                                    aria-label="Dismiss"
                                    on:click=move |_| set_gated_note.set(None)
                                >
                                    "✕"
                                </button>
                            </div>
                        }
                            .into_any()
                    }
                    Some("download") => {
                        view! {
                            <div class="mews2-tile-note">
                                <span>
                                    "Download needs the file bytes from the backend — not available yet."
                                </span>
                                <button
                                    type="button"
                                    aria-label="Dismiss"
                                    on:click=move |_| set_gated_note.set(None)
                                >
                                    "✕"
                                </button>
                            </div>
                        }
                            .into_any()
                    }
                    _ => view! { <div></div> }.into_any(),
                }
            }}
            {move || {
                if rename_open.get() {
                    view! {
                        <div>
                            <div
                                class="mews2-dialog-backdrop"
                                on:click=move |_| set_rename_open.set(false)
                            ></div>
                            <div
                                class="mews2-dialog-card"
                                role="dialog"
                                aria-label="Rename file"
                            >
                                <h2 class="mews2-dialog-title">"Rename"</h2>
                                <input
                                    type="text"
                                    class="mews2-text-input"
                                    aria-label="File name"
                                    prop:value=rename_draft
                                    on:input=move |ev| {
                                        set_rename_draft.set(event_target_value(&ev))
                                    }
                                />
                                <div class="mews2-dialog-actions">
                                    <button
                                        type="button"
                                        class="mews2-btn"
                                        on:click=move |_| set_rename_open.set(false)
                                    >
                                        "Cancel"
                                    </button>
                                    <button
                                        type="button"
                                        class="mews2-btn mews2-btn-primary"
                                        on:click=move |_| {
                                            let name = rename_draft.get().trim().to_string();
                                            if !name.is_empty() {
                                                files
                                                    .update(|list| {
                                                        if let Some(f) = list
                                                            .iter_mut()
                                                            .find(|f| f.id == id)
                                                        {
                                                            f.title = name;
                                                        }
                                                    });
                                            }
                                            set_rename_open.set(false);
                                        }
                                    >
                                        "Save"
                                    </button>
                                </div>
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            {move || {
                if confirm_delete.get() {
                    view! {
                        <div>
                            <div
                                class="mews2-dialog-backdrop"
                                on:click=move |_| set_confirm_delete.set(false)
                            ></div>
                            <div
                                class="mews2-dialog-card"
                                role="alertdialog"
                                aria-label="Delete file"
                            >
                                <h2 class="mews2-dialog-title">
                                    {format!("Delete “{}”?", title_now())}
                                </h2>
                                <p class="mews2-dialog-body">
                                    "This removes the tile from the Library list. The underlying file is not touched in this build."
                                </p>
                                <div class="mews2-dialog-actions">
                                    <button
                                        type="button"
                                        class="mews2-btn"
                                        on:click=move |_| set_confirm_delete.set(false)
                                    >
                                        "Cancel"
                                    </button>
                                    <button
                                        type="button"
                                        class="mews2-btn mews2-btn-danger"
                                        on:click=move |_| {
                                            files.update(|list| list.retain(|f| f.id != id));
                                            set_confirm_delete.set(false);
                                        }
                                    >
                                        "Delete"
                                    </button>
                                </div>
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
        </div>
    }
}

/// Library, Files tab (c29): header with the System Files folder pill,
/// Files/Media toggle with Files selected, thumbnail grid of small cards
/// with file-type icons. `on_navigate` is forwarded to the drawer; see
/// `NavDrawer`. Fix pass 13, #16: tiles are backed by a shared list so
/// the per-item menu (Pin/Rename/Delete) works here too.
#[component]
pub fn LibraryFilesTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let files = RwSignal::new(sample_library_files());
    let (files_selected, set_files_selected) = signal(true);
    let (drawer_open, set_drawer_open) = signal(false);
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <header class="mews2-header">
                <button
                    type="button"
                    class="mews2-icon-btn"
                    aria-label="Menu"
                    on:click=move |_| set_drawer_open.set(true)
                >
                    "☰"
                </button>
                <div class="mews2-avatar-wrap">
                    <div class="mews2-folder-pill">"📁 System Files"</div>
                    <div class="mews2-avatar" aria-label="Cobalt avatar">"🧑‍🚀"</div>
                    <div class="mews2-avatar-name">"Cobalt"</div>
                </div>
                <span style="width:48px"></span>
            </header>
            {move || {
                if drawer_open.get() {
                    view! {
                        <NavDrawer
                            on_close=Callback::new(move |_| set_drawer_open.set(false))
                            on_navigate=on_navigate
                        />
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            <h1 class="mews2-heading">"Library"</h1>
            <FilesMediaToggle files_selected set_files_selected />
            <div class="mews2-grid">
                {move || {
                    let mut list = files.get();
                    list.sort_by_key(|f| !f.pinned);
                    list
                        .into_iter()
                        .map(|f| view! { <LibraryTile file=f files /> })
                        .collect_view()
                }}
            </div>
        </div>
    }
}

/// Library, Media tab (c30): Media selected, a 3-column grid of dark
/// placeholder tiles. Fix pass 13, #55: the "No media yet" text is gone
/// — the capture shows placeholder tiles and no text, and an empty Media
/// view is a loading look, not an empty state.
#[component]
pub fn LibraryMediaTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (files_selected, set_files_selected) = signal(false);
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <TabHeader
                on_navigate=on_navigate
                about_text="The browsable catalog of content made and saved for you."
            />
            <h1 class="mews2-heading">"Library"</h1>
            <FilesMediaToggle files_selected set_files_selected />
            {media_skeleton_grid()}
        </div>
    }
}

/// Library, Files tab, loading state (c31): Files selected, a spinner in
/// the center of an otherwise empty screen. Fix pass 13, #55: the
/// spinner uses the shared `.mews-spinner` class from ui/app/style.css.
#[component]
pub fn LibraryLoadingTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (files_selected, set_files_selected) = signal(true);
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <TabHeader
                on_navigate=on_navigate
                about_text="The browsable catalog of content made and saved for you."
            />
            <h1 class="mews2-heading">"Library"</h1>
            <FilesMediaToggle files_selected set_files_selected />
            <div class="mews2-spinner-wrap" role="status" aria-label="Loading">
                <div class="mews-spinner" role="status" aria-label="Loading"></div>
            </div>
        </div>
    }
}

/// The full Library tab: Files and Media toggle switching between the
/// grid, the Media placeholder tiles, and the loading state.
/// `on_navigate` is forwarded to the drawer; see `NavDrawer`.
/// Fix pass 13, #29: the "📁 System Files" folder pill is in the header.
/// #55: the discarded loading setter is now used — switching Files/Media
/// (and the first mount) shows the shared `.mews-spinner` briefly while
/// the content "loads" (a frame-level stand-in for the async fetch the
/// HTTP layer will do), then the grid or the Media placeholder tiles.
#[component]
pub fn LibraryTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (files_selected, set_files_selected) = signal(true);
    let (loading, set_loading) = signal(true);
    let files = RwSignal::new(sample_library_files());
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    // Every Files/Media switch re-runs the brief loading state, so the
    // spinner branch is reachable instead of dead code.
    let _loading_effect = Effect::new(move |_| {
        files_selected.get();
        set_loading.set(true);
        run_after_ms(350, move || set_loading.set(false));
    });
    view! {
        <div class="mews2-tabs">
            <TabsStyles />
            <TabHeader
                on_navigate=on_navigate
                folder_pill="📁 System Files"
                about_text="The browsable catalog of content made and saved for you."
            />
            <h1 class="mews2-heading">"Library"</h1>
            <FilesMediaToggle files_selected set_files_selected />
            {move || {
                if loading.get() {
                    view! {
                        <div class="mews2-spinner-wrap" role="status" aria-label="Loading">
                            <div class="mews-spinner" role="status" aria-label="Loading"></div>
                        </div>
                    }
                        .into_any()
                } else if files_selected.get() {
                    let mut list = files.get();
                    list.sort_by_key(|f| !f.pinned);
                    view! {
                        <div class="mews2-grid">
                            {list
                                .into_iter()
                                .map(|f| view! { <LibraryTile file=f files /> })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <>{media_skeleton_grid()}</> }.into_any()
                }
            }}
        </div>
    }
}

// ---------------------------------------------------------------------------
// Goals tab (c32, c33).
// ---------------------------------------------------------------------------

/// Expanded/collapsed state for the Goals "Show 6 more" list (F27).
/// Module-level, so it survives the tab remounting on navigation while
/// the app is open. `RwSignal` is arena-stored, not owner-bound, so the
/// stored handle stays valid after the tab unmounts.
static GOALS_SHOW_MORE: std::sync::OnceLock<RwSignal<bool>> = std::sync::OnceLock::new();

fn goals_show_more() -> RwSignal<bool> {
    *GOALS_SHOW_MORE.get_or_init(|| RwSignal::new(false))
}

/// What the Goals filter menu sorts by first. Matches c32: Tracking and
/// Goals are checkmark rows, Completed goals is a radio row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GoalsShowFirst {
    Tracking,
    Goals,
    Completed,
}

// ---------------------------------------------------------------------------
// Goals persistence (fix pass 13, #18). Self-contained in this crate:
// completion, deletions, renames, and user-created goals persist in
// localStorage under `mews2-goals-*` keys. No shared module, no backend.
// The sample goals are the seed; the stored overlays win on load.
// ---------------------------------------------------------------------------

const GOALS_DONE_KEY: &str = "mews2-goals-done";
const GOALS_DELETED_KEY: &str = "mews2-goals-deleted";
const GOALS_CREATED_KEY: &str = "mews2-goals-created";
const GOALS_EDITS_KEY: &str = "mews2-goals-edits";

/// Field separator inside a stored line. Titles and subtitles in this
/// app contain no control characters, so U+001F is a safe split point.
const GOALS_SEP: char = '\u{1f}';

fn ls_get(key: &str) -> Option<String> {
    local_storage()?.get_item(key).ok()?
}

fn ls_set(key: &str, value: &str) {
    if let Some(storage) = local_storage() {
        let _ = storage.set_item(key, value);
    }
}

fn ls_id_set(key: &str) -> HashSet<String> {
    ls_get(key)
        .map(|v| {
            v.split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect()
        })
        .unwrap_or_default()
}

/// Write the whole goal list back to localStorage: completed ids,
/// deleted sample ids, created goals, and renamed sample titles.
fn persist_goals(goals: &[Goal]) {
    let done: Vec<&str> = goals
        .iter()
        .filter(|g| g.done)
        .map(|g| g.id.as_str())
        .collect();
    ls_set(GOALS_DONE_KEY, &done.join(","));
    let present: HashSet<&str> = goals.iter().map(|g| g.id.as_str()).collect();
    let samples = sample_goals();
    let deleted: Vec<&str> = samples
        .iter()
        .map(|g| g.id.as_str())
        .filter(|id| !present.contains(id))
        .collect();
    ls_set(GOALS_DELETED_KEY, &deleted.join(","));
    let created: Vec<String> = goals
        .iter()
        .filter(|g| g.id.starts_with("created-"))
        .map(|g| format!("{}{}{}{}{}", g.id, GOALS_SEP, g.title, GOALS_SEP, g.subtitle))
        .collect();
    ls_set(GOALS_CREATED_KEY, &created.join("\n"));
    let edits: Vec<String> = goals
        .iter()
        .filter_map(|g| {
            samples
                .iter()
                .find(|s| s.id == g.id)
                .filter(|s| s.title != g.title)
                .map(|_| format!("{}{}{}", g.id, GOALS_SEP, g.title))
        })
        .collect();
    ls_set(GOALS_EDITS_KEY, &edits.join("\n"));
}

/// Load the goal list: samples minus deleted, with stored completion,
/// renames, and user-created goals applied.
fn load_goals() -> Vec<Goal> {
    let done = ls_id_set(GOALS_DONE_KEY);
    let deleted = ls_id_set(GOALS_DELETED_KEY);
    let edits: HashMap<String, String> = ls_get(GOALS_EDITS_KEY)
        .map(|v| {
            v.lines()
                .filter_map(|line| {
                    let mut parts = line.split(GOALS_SEP);
                    match (parts.next(), parts.next()) {
                        (Some(id), Some(title)) => {
                            Some((id.to_string(), title.to_string()))
                        }
                        _ => None,
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let mut goals: Vec<Goal> = sample_goals()
        .into_iter()
        .filter(|g| !deleted.contains(&g.id))
        .map(|mut g| {
            if done.contains(&g.id) {
                g.done = true;
            }
            if let Some(title) = edits.get(&g.id) {
                g.title = title.clone();
            }
            g
        })
        .collect();
    if let Some(created) = ls_get(GOALS_CREATED_KEY) {
        for line in created.lines() {
            let mut parts = line.split(GOALS_SEP);
            if let (Some(id), Some(title), Some(subtitle)) =
                (parts.next(), parts.next(), parts.next())
            {
                goals.push(Goal {
                    id: id.to_string(),
                    title: title.to_string(),
                    subtitle: subtitle.to_string(),
                    done: done.contains(id),
                });
            }
        }
    }
    goals
}

/// The three-dots filter menu over the Goals screen (c32). F24: ONE
/// "Show subtitles" checkbox row that toggles, then a divider, "Show
/// first" (grey), Tracking (checked) and Goals checkmark rows, a divider,
/// and a "Completed goals" radio row. Every selection closes the menu;
/// Escape and backdrop click close it too. The card renders in-flow
/// below the header, capped at 420px, so it never clips the heading.
#[component]
pub fn GoalsFilterMenu(
    show_subtitles: ReadSignal<bool>,
    set_show_subtitles: WriteSignal<bool>,
    show_first: ReadSignal<GoalsShowFirst>,
    set_show_first: WriteSignal<GoalsShowFirst>,
    on_close: Callback<()>,
) -> impl IntoView {
    // F24: Escape closes the menu. The listener lives only while the
    // menu is mounted and is removed on unmount.
    let handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            on_close.run(());
        }
    });
    on_cleanup(move || handle.remove());
    let close = move |_| on_close.run(());
    view! {
        <div class="mews2-filter-backdrop" on:click=close></div>
        <div class="mews2-filter-card" role="menu" aria-label="Goals options">
            <button
                type="button"
                class="mews2-filter-row"
                role="menuitemcheckbox"
                aria-checked=move || show_subtitles.get()
                on:click=move |_| {
                    set_show_subtitles.update(|s| *s = !*s);
                    on_close.run(());
                }
            >
                <span class="check">{move || if show_subtitles.get() { "✓" } else { "" }}</span>
                "Show subtitles"
            </button>
            <div class="mews2-filter-div"></div>
            <div class="mews2-filter-row mews2-filter-grey">"Show first"</div>
            <button
                type="button"
                class="mews2-filter-row"
                role="menuitemradio"
                aria-checked=move || show_first.get() == GoalsShowFirst::Tracking
                on:click=move |_| {
                    set_show_first.set(GoalsShowFirst::Tracking);
                    on_close.run(());
                }
            >
                <span class="check">
                    {move || if show_first.get() == GoalsShowFirst::Tracking { "✓" } else { "" }}
                </span>
                "Tracking"
            </button>
            <button
                type="button"
                class="mews2-filter-row"
                role="menuitemradio"
                aria-checked=move || show_first.get() == GoalsShowFirst::Goals
                on:click=move |_| {
                    set_show_first.set(GoalsShowFirst::Goals);
                    on_close.run(());
                }
            >
                <span class="check">
                    {move || if show_first.get() == GoalsShowFirst::Goals { "✓" } else { "" }}
                </span>
                "Goals"
            </button>
            <div class="mews2-filter-div"></div>
            <button
                type="button"
                class="mews2-filter-row"
                role="menuitemradio"
                aria-checked=move || show_first.get() == GoalsShowFirst::Completed
                on:click=move |_| {
                    set_show_first.set(GoalsShowFirst::Completed);
                    on_close.run(());
                }
            >
                <span class="radio"></span>
                "Completed goals"
            </button>
        </div>
    }
}

/// One goal row (c33): empty checkbox left, title and subtitle, three
/// dots right. Fix pass 13, #18: the row reads its state from the shared
/// `goals` list (no row-local copy), so the checkbox toggle persists.
/// The ⋮ menu works: Edit goal opens a rename dialog, Mark complete /
/// Mark incomplete toggles completion, Delete goal asks first and then
/// removes the row — all against the shared list, persisted to
/// localStorage.
#[component]
fn GoalRow(
    goals: RwSignal<Vec<Goal>>,
    id: String,
    show_subtitles: ReadSignal<bool>,
) -> impl IntoView {
    let (menu_open, set_menu_open) = signal(false);
    let (confirm_delete, set_confirm_delete) = signal(false);
    let (editing, set_editing) = signal(false);
    let (edit_draft, set_edit_draft) = signal(String::new());
    let goal_id = id.clone();
    // Derived signals (Copy), so the checkbox, the menu, and the dialogs
    // can each read the row's current state from the shared list.
    let done: Signal<bool> = Signal::derive({
        let id = goal_id.clone();
        move || {
            goals
                .get()
                .into_iter()
                .find(|g| g.id == id)
                .map(|g| g.done)
                .unwrap_or(false)
        }
    });
    let title: Signal<String> = Signal::derive({
        let id = goal_id.clone();
        move || {
            goals
                .get()
                .into_iter()
                .find(|g| g.id == id)
                .map(|g| g.title)
                .unwrap_or_default()
        }
    });
    let subtitle: Signal<String> = Signal::derive({
        let id = goal_id.clone();
        move || {
            goals
                .get()
                .into_iter()
                .find(|g| g.id == id)
                .map(|g| g.subtitle)
                .unwrap_or_default()
        }
    });
    let toggle = {
        let id = goal_id.clone();
        Callback::new(move |_: ()| {
            goals.update(|list| {
                if let Some(g) = list.iter_mut().find(|g| g.id == id) {
                    g.done = !g.done;
                }
            });
            persist_goals(&goals.get_untracked());
        })
    };
    let menu_items = move || {
        let mark = if done.get() {
            "Mark incomplete"
        } else {
            "Mark complete"
        };
        vec![
            "Edit goal".to_string(),
            mark.to_string(),
            "Delete goal".to_string(),
        ]
    };
    let edit_id = goal_id.clone();
    let delete_id = goal_id.clone();
    view! {
        <div>
            <div class="mews2-goal-row">
                <button
                    type="button"
                    class="mews2-checkbox"
                    aria-checked=move || done.get()
                    aria-label=move || format!("Complete {}", title.get())
                    on:click=move |_| toggle.run(())
                >
                    {move || if done.get() { "✓" } else { "" }}
                </button>
                <div class="mews2-goal-body">
                    <div class="mews2-goal-title">{move || title.get()}</div>
                    {move || {
                        if show_subtitles.get() {
                            view! { <div class="mews2-goal-sub">{move || subtitle.get()}</div> }
                                .into_any()
                        } else {
                            view! { <div></div> }.into_any()
                        }
                    }}
                </div>
                <button
                    type="button"
                    class="mews2-dots"
                    aria-label="Goal options"
                    on:click=move |_| set_menu_open.set(true)
                >
                    "⋮"
                </button>
            </div>
            {move || {
                if menu_open.get() {
                    view! {
                        <OptionsMenu
                            items=menu_items()
                            on_close=Callback::new(move |_| set_menu_open.set(false))
                            on_select=Callback::new(move |label: String| match label.as_str() {
                                "Edit goal" => {
                                    set_edit_draft.set(title.get());
                                    set_editing.set(true);
                                }
                                "Mark complete" | "Mark incomplete" => toggle.run(()),
                                "Delete goal" => set_confirm_delete.set(true),
                                _ => {}
                            })
                        />
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            {move || {
                if editing.get() {
                    // Clone per render: the Save handler below moves its
                    // own copy, and this closure re-runs.
                    let edit_id = edit_id.clone();
                    view! {
                        <div>
                            <div
                                class="mews2-dialog-backdrop"
                                on:click=move |_| set_editing.set(false)
                            ></div>
                            <div
                                class="mews2-dialog-card"
                                role="dialog"
                                aria-label="Edit goal"
                            >
                                <h2 class="mews2-dialog-title">"Edit goal"</h2>
                                <input
                                    type="text"
                                    class="mews2-text-input"
                                    aria-label="Goal name"
                                    prop:value=edit_draft
                                    on:input=move |ev| {
                                        set_edit_draft.set(event_target_value(&ev))
                                    }
                                />
                                <div class="mews2-dialog-actions">
                                    <button
                                        type="button"
                                        class="mews2-btn"
                                        on:click=move |_| set_editing.set(false)
                                    >
                                        "Cancel"
                                    </button>
                                    <button
                                        type="button"
                                        class="mews2-btn mews2-btn-primary"
                                        on:click=move |_| {
                                            let name = edit_draft.get().trim().to_string();
                                            if !name.is_empty() {
                                                let id = edit_id.clone();
                                                goals
                                                    .update(|list| {
                                                        if let Some(g) = list
                                                            .iter_mut()
                                                            .find(|g| g.id == id)
                                                        {
                                                            g.title = name;
                                                        }
                                                    });
                                                persist_goals(&goals.get_untracked());
                                            }
                                            set_editing.set(false);
                                        }
                                    >
                                        "Save"
                                    </button>
                                </div>
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            {move || {
                if confirm_delete.get() {
                    // Clone per render: the Delete handler below moves its
                    // own copy, and this closure re-runs.
                    let delete_id = delete_id.clone();
                    view! {
                        <div>
                            <div
                                class="mews2-dialog-backdrop"
                                on:click=move |_| set_confirm_delete.set(false)
                            ></div>
                            <div
                                class="mews2-dialog-card"
                                role="alertdialog"
                                aria-label="Delete goal"
                            >
                                <h2 class="mews2-dialog-title">
                                    {format!("Delete “{}”?", title.get())}
                                </h2>
                                <p class="mews2-dialog-body">
                                    "This removes the goal from your list. Cobalt stops tracking it."
                                </p>
                                <div class="mews2-dialog-actions">
                                    <button
                                        type="button"
                                        class="mews2-btn"
                                        on:click=move |_| set_confirm_delete.set(false)
                                    >
                                        "Cancel"
                                    </button>
                                    <button
                                        type="button"
                                        class="mews2-btn mews2-btn-danger"
                                        on:click=move |_| {
                                            let id = delete_id.clone();
                                            goals.update(|list| list.retain(|g| g.id != id));
                                            persist_goals(&goals.get_untracked());
                                            set_confirm_delete.set(false);
                                        }
                                    >
                                        "Delete"
                                    </button>
                                </div>
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
        </div>
    }
}

/// The Goals tab (c33), with the c32 filter menu. Heading Goals, green
/// dot and Tracking in green, goal rows, "Show 6 more", then "Create a
/// goal" with the category rows, each with a plus on the right.
/// `on_navigate` is forwarded to the drawer; see `NavDrawer`.
/// Fix pass 13, #18/#30/#31: the list is a shared signal loaded from
/// localStorage, so checkbox completion, menu actions, and created goals
/// persist; "Show first" reorders the list (Tracking: incomplete first,
/// Completed goals: completed first, Goals: capture order); "Show 6
/// more" expands AND collapses with the label updating ("Show 6 more" /
/// "Show less"); a category "+" opens an inline creation row whose Add
/// appends the goal to the list. The button only appears once the list
/// grows past the 4-row page — the four sample goals fill the page, so
/// creating one goal reveals it.
#[component]
pub fn GoalsTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let goals = RwSignal::new(load_goals());
    let (next_created, set_next_created) = signal(
        goals
            .get_untracked()
            .iter()
            .filter(|g| g.id.starts_with("created-"))
            .count(),
    );
    let (show_subtitles, set_show_subtitles) = signal(true);
    let (show_first, set_show_first) = signal(GoalsShowFirst::Tracking);
    let (menu_open, set_menu_open) = signal(false);
    let (drawer_open, set_drawer_open) = signal(false);
    let (creating, set_creating) = signal::<Option<&'static str>>(None);
    let (create_draft, set_create_draft) = signal(String::new());
    let show_more = goals_show_more();
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <TabsStyles />
            <header class="mews2-header">
                <button
                    type="button"
                    class="mews2-icon-btn"
                    aria-label="Menu"
                    on:click=move |_| set_drawer_open.set(true)
                >
                    "☰"
                </button>
                <div class="mews2-avatar-wrap">
                    <div class="mews2-avatar" aria-label="Cobalt avatar">"🧑‍🚀"</div>
                    <div class="mews2-avatar-name">"Cobalt"</div>
                </div>
                <button
                    type="button"
                    class="mews2-icon-btn"
                    aria-label="Goals options"
                    on:click=move |_| set_menu_open.set(true)
                >
                    "⋯"
                </button>
            </header>
            {move || {
                if drawer_open.get() {
                    view! {
                        <NavDrawer
                            on_close=Callback::new(move |_| set_drawer_open.set(false))
                            on_navigate=on_navigate
                        />
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            {move || {
                if menu_open.get() {
                    view! {
                        <GoalsFilterMenu
                            show_subtitles
                            set_show_subtitles
                            show_first
                            set_show_first
                            on_close=Callback::new(move |_| set_menu_open.set(false))
                        />
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            <h1 class="mews2-heading">"Goals"</h1>
            <div class="mews2-tracking">
                <span class="dot"></span>
                "Tracking"
            </div>
            {move || {
                let mut list = goals.get();
                match show_first.get() {
                    GoalsShowFirst::Tracking => list.sort_by_key(|g| g.done),
                    GoalsShowFirst::Completed => list.sort_by_key(|g| !g.done),
                    GoalsShowFirst::Goals => {}
                }
                let visible = if show_more.get() { list.len() } else { list.len().min(4) };
                list
                    .into_iter()
                    .take(visible)
                    .map(|g| {
                        let id = g.id.clone();
                        view! { <GoalRow goals id show_subtitles /> }
                    })
                    .collect_view()
            }}
            {move || {
                let total = goals.get().len();
                if total > 4 {
                    view! {
                        <button
                            type="button"
                            class="mews2-show-more"
                            on:click=move |_| show_more.update(|s| *s = !*s)
                        >
                            "⋮⋮ "
                            {move || if show_more.get() { "Show less" } else { "Show 6 more" }}
                        </button>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            <div class="mews2-create-title">"Create a goal"</div>
            <p class="mews2-create-sub">
                "Pick a category, tell me a little about what you're after, and I'll build a personalized plan that evolves with you."
            </p>
            {move || {
                match creating.get() {
                    Some(cat) => {
                        view! {
                            <div class="mews2-create-form">
                                <div class="mews2-create-form-title">
                                    {format!("New {cat} goal")}
                                </div>
                                <input
                                    type="text"
                                    class="mews2-text-input"
                                    aria-label="Goal name"
                                    placeholder="What are you after?"
                                    prop:value=create_draft
                                    on:input=move |ev| {
                                        set_create_draft.set(event_target_value(&ev))
                                    }
                                />
                                <div class="mews2-dialog-actions">
                                    <button
                                        type="button"
                                        class="mews2-btn"
                                        on:click=move |_| {
                                            set_create_draft.set(String::new());
                                            set_creating.set(None);
                                        }
                                    >
                                        "Cancel"
                                    </button>
                                    <button
                                        type="button"
                                        class="mews2-btn mews2-btn-primary"
                                        on:click=move |_| {
                                            let name = create_draft.get().trim().to_string();
                                            if !name.is_empty() {
                                                let n = next_created.get();
                                                set_next_created.set(n + 1);
                                                goals
                                                    .update(|list| {
                                                        list.push(Goal {
                                                            id: format!("created-{n}"),
                                                            title: name,
                                                            subtitle: cat.to_string(),
                                                            done: false,
                                                        })
                                                    });
                                                persist_goals(&goals.get_untracked());
                                            }
                                            set_create_draft.set(String::new());
                                            set_creating.set(None);
                                        }
                                    >
                                        "Add goal"
                                    </button>
                                </div>
                            </div>
                        }
                            .into_any()
                    }
                    None => view! { <div></div> }.into_any(),
                }
            }}
            {GOAL_CATEGORIES
                .iter()
                .map(|cat| {
                    let cat = *cat;
                    view! {
                        <div class="mews2-cat-row">
                            <span class="mews2-cat-icon" aria-hidden="true"></span>
                            <span>{cat}</span>
                            <button
                                type="button"
                                class="mews2-cat-plus"
                                aria-label=format!("Create a {} goal", cat)
                                on:click=move |_| {
                                    set_create_draft.set(String::new());
                                    set_creating.set(Some(cat));
                                }
                            >
                                "+"
                            </button>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}

// ---------------------------------------------------------------------------
// Ideas tab (c34).
// ---------------------------------------------------------------------------

/// Row icon for an idea card (F8): inline SVG line icon, 24x24 viewBox,
/// `currentColor`, 2px stroke — the same style as the header icons in
/// `ui-core/shell/src/icons.rs`. One icon per key, no emoji.
#[component]
fn IdeaIcon(kind: &'static str) -> impl IntoView {
    let paths = match kind {
        "package" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z" />
                <path d="m3.3 7 8.7 5 8.7-5" />
                <path d="M12 22V12" />
            </svg>
        }
        .into_any(),
        "folder" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z" />
            </svg>
        }
        .into_any(),
        "mail" => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="2" y="4" width="20" height="16" rx="2" />
                <path d="m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7" />
            </svg>
        }
        .into_any(),
        _ => view! {
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 2l2.4 7.6L22 12l-7.6 2.4L12 22l-2.4-7.6L2 12l7.6-2.4Z" />
            </svg>
        }
        .into_any(),
    };
    view! { <>{paths}</> }
}

/// One idea card (c34): SVG icon left, bold title, grey body.
/// Tapping (or Enter) opens the idea's detail view (F47).
/// Fix pass 13, #17: holding the card (~700ms) dismisses it locally
/// via `on_dismiss` — the card dims while held so the hold has visible
/// feedback, and releasing early cancels. A plain tap still selects.
#[component]
fn IdeaCard(idea: Idea, on_select: Callback<Idea>, on_dismiss: Callback<String>) -> impl IntoView {
    let for_click = idea.clone();
    let for_key = idea.clone();
    let id = idea.id.to_string();
    let (pressing, set_pressing) = signal(false);
    let (timer, set_timer) = signal::<Option<i32>>(None);
    let (icon, title, body) = (idea.icon, idea.title, idea.body);
    let arm_press = Callback::new(move |_: ()| {
        set_pressing.set(true);
        let dismiss_id = id.clone();
        let closure = wasm_bindgen::closure::Closure::once(move || {
            set_pressing.set(false);
            on_dismiss.run(dismiss_id);
        });
        if let Some(window) = web_sys::window() {
            if let Ok(handle) = window
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    closure.as_ref().unchecked_ref(),
                    700,
                )
            {
                closure.forget();
                set_timer.set(Some(handle));
            }
        }
    });
    let disarm_press = Callback::new(move |_: ()| {
        set_pressing.set(false);
        if let Some(handle) = timer.get_untracked() {
            if let Some(window) = web_sys::window() {
                window.clear_timeout_with_handle(handle);
            }
            set_timer.set(None);
        }
    });
    view! {
        <div
            class="mews2-idea-card"
            role="button"
            tabindex="0"
            style=move || if pressing.get() { "opacity:0.55;" } else { "" }
            on:pointerdown=move |_| arm_press.run(())
            on:pointerup=move |_| disarm_press.run(())
            on:pointerleave=move |_| disarm_press.run(())
            on:pointercancel=move |_| disarm_press.run(())
            on:contextmenu=move |ev| ev.prevent_default()
            on:click=move |_| on_select.run(for_click.clone())
            on:keydown=move |ev| {
                if ev.key() == "Enter" {
                    on_select.run(for_key.clone());
                }
            }
        >
            <div class="mews2-idea-emoji"><IdeaIcon kind=icon /></div>
            <div>
                <div class="mews2-idea-title">{title}</div>
                <div class="mews2-idea-body">{body}</div>
            </div>
        </div>
    }
}

/// The Ideas tab (c34): heading Ideas, cards in capture order. Tapping
/// a card opens its detail view (title + body from the sample data, with
/// a back button to the list, F47). Detail content needing backend data
/// is function phase (D2); only the navigation is frame work.
/// Fix pass 13, #17: the detail view has a "Let's do it" build action
/// that routes to chat/agent via `on_navigate` ("chat") and shows
/// "Opening chat…" as its frame feedback; long-pressing a card dismisses
/// it locally, with a dismiss bar and Undo.
#[component]
pub fn IdeasTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let ideas = sample_ideas();
    let (selected, set_selected) = signal::<Option<Idea>>(None);
    let (dismissed, set_dismissed) = signal(Vec::<String>::new());
    let (doing_it, set_doing_it) = signal(false);
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <TabsStyles />
            <TabHeader
                on_navigate=on_navigate
                about_text="Ideas are suggestions from Cobalt — pick one and it builds it."
            />
            {move || match selected.get() {
                Some(idea) => {
                    let (icon, title, body) = (idea.icon, idea.title, idea.body);
                    view! {
                        <div>
                            <button
                                type="button"
                                class="mews2-detail-back"
                                on:click=move |_| {
                                    set_doing_it.set(false);
                                    set_selected.set(None);
                                }
                            >
                                "‹ Back"
                            </button>
                            <div class="mews2-idea-emoji"><IdeaIcon kind=icon /></div>
                            <h1 class="mews2-detail-title">{title}</h1>
                            <p class="mews2-detail-body">{body}</p>
                            <button
                                type="button"
                                class="mews2-lets-do-it"
                                on:click=move |_| {
                                    set_doing_it.set(true);
                                    on_navigate.run("chat");
                                }
                            >
                                {move || {
                                    if doing_it.get() { "Opening chat…" } else { "✦ Let's do it" }
                                }}
                            </button>
                        </div>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <div>
                            <h1 class="mews2-heading">"Ideas"</h1>
                            {move || {
                                let d = dismissed.get();
                                if d.is_empty() {
                                    view! { <div></div> }.into_any()
                                } else {
                                    view! {
                                        <div class="mews2-dismiss-bar">
                                            <span>
                                                {format!(
                                                    "{} idea{} dismissed",
                                                    d.len(),
                                                    if d.len() == 1 { "" } else { "s" },
                                                )}
                                            </span>
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    set_dismissed.update(|v| {
                                                        v.pop();
                                                    })
                                                }
                                            >
                                                "Undo"
                                            </button>
                                        </div>
                                    }
                                        .into_any()
                                }
                            }}
                            {ideas
                                .clone()
                                .into_iter()
                                .filter(|i| !dismissed.get().contains(&i.id.to_string()))
                                .map(|i| {
                                    let idea = i.clone();
                                    view! {
                                        <IdeaCard
                                            idea=i
                                            on_select=Callback::new(move |_| {
                                                set_doing_it.set(false);
                                                set_selected.set(Some(idea.clone()))
                                            })
                                            on_dismiss=Callback::new(move |id: String| {
                                                set_dismissed.update(|v| v.push(id))
                                            })
                                        />
                                    }
                                })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}
