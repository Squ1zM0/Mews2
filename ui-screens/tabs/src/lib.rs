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

// ---------------------------------------------------------------------------
// Sample data, taken from captures c29-c34. These are the items visible in
// Freddy's live screenshots, used here as the clone's seed data.
// ---------------------------------------------------------------------------

/// One tile in the Library Files 3-column grid.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryFile {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub kind: LibraryFileKind,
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
            title: "Featured",
            subtitle: "Google Calendar, Finances (Plaid), Messenger",
            kind: LibraryFileKind::Featured,
        },
        LibraryFile {
            id: "booth-front",
            title: "Vocal Recording Booth",
            subtitle: "Front elevation",
            kind: LibraryFileKind::Plan,
        },
        LibraryFile {
            id: "booth-top",
            title: "Vocal Recording Booth",
            subtitle: "Top view plan",
            kind: LibraryFileKind::Plan,
        },
        LibraryFile {
            id: "unistrut-back",
            title: "Unistrut",
            subtitle: "Back / web face",
            kind: LibraryFileKind::Plan,
        },
        LibraryFile {
            id: "unistrut-slot",
            title: "Unistrut",
            subtitle: "Open slot face",
            kind: LibraryFileKind::Plan,
        },
        LibraryFile {
            id: "flash-nosotros",
            title: "Nosotros comemos juntos",
            subtitle: "We eat together",
            kind: LibraryFileKind::Flashcard,
        },
        LibraryFile {
            id: "flash-perro",
            title: "el perro",
            subtitle: "dog",
            kind: LibraryFileKind::Flashcard,
        },
        LibraryFile {
            id: "flash-casa",
            title: "la casa",
            subtitle: "house",
            kind: LibraryFileKind::Flashcard,
        },
        LibraryFile {
            id: "flash-arbol",
            title: "el árbol",
            subtitle: "tree",
            kind: LibraryFileKind::Flashcard,
        },
        LibraryFile {
            id: "vpt",
            title: "Voice Project Tracker",
            subtitle: "Audition for Rowan Prince Carbone",
            kind: LibraryFileKind::Screenshot,
        },
    ]
}

/// One goal row, as shown in c33.
#[derive(Clone, Debug, PartialEq)]
pub struct Goal {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub done: bool,
}

pub fn sample_goals() -> Vec<Goal> {
    vec![
        Goal {
            id: "hayden-birthday",
            title: "Hayden Harwood birthday wish",
            subtitle: "Hayden's birthday is tomorrow, December 6 at 9:00 AM.",
            done: false,
        },
        Goal {
            id: "greatest-era",
            title: "The Greatest Era in History auditions",
            subtitle: "Seven unpaid guard/bandit auditions remain open with the \
                       deadline extended to December 31.",
            done: false,
        },
        Goal {
            id: "orion",
            title: "Orion (Trials of the Forgotten) audition",
            subtitle: "Orion carded as Interested, due Sunday, January 3, 2027 \
                       at 5 PM MST; recording obligation set, awaiting recording.",
            done: false,
        },
        Goal {
            id: "house-framing",
            title: "Two-story house framing model",
            subtitle: "Shadow fixed and labels snap flat in Top and Low Iso; \
                       Front view phone check and Mews2 share approval still pending.",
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
            .mews2-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(150px,1fr));gap:8px;background:#000}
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
            .mews2-spinner{width:32px;height:32px;border-radius:50%;border:3px solid #3a3a3c;border-top-color:#8e8e93;animation:mews2-spin 1s linear infinite}
            @keyframes mews2-spin{to{transform:rotate(360deg)}}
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
/// backdrop click, and on picking an item. The items are frame only.
#[component]
fn OptionsMenu(items: &'static [&'static str], on_close: Callback<()>) -> impl IntoView {
    let handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            on_close.run(());
        }
    });
    on_cleanup(move || handle.remove());
    let close = move |_| on_close.run(());
    view! {
        <div class="mews2-filter-backdrop" on:click=close></div>
        <div class="mews2-filter-card" role="menu" aria-label="Options">
            {items
                .iter()
                .map(|item| {
                    let label = *item;
                    view! {
                        <button
                            type="button"
                            class="mews2-filter-row"
                            role="menuitem"
                            on:click=close
                        >
                            {label}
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
#[component]
pub fn TabHeader(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (drawer_open, set_drawer_open) = signal(false);
    let (menu_open, set_menu_open) = signal(false);
    // Leptos 0.8 optional Option props take the inner value at the call
    // site, so unwrap once here and forward the plain callback.
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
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
                        items=&["Settings", "Status", "About this tab"]
                        on_close=Callback::new(move |_| set_menu_open.set(false))
                    />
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

#[component]
fn LibraryTile(file: LibraryFile) -> impl IntoView {
    let class = match file.kind {
        LibraryFileKind::Featured => "mews2-tile",
        LibraryFileKind::Plan => "mews2-tile mews2-tile-plan",
        LibraryFileKind::Flashcard => "mews2-tile mews2-tile-flash",
        LibraryFileKind::Screenshot => "mews2-tile mews2-tile-shot",
    };
    let (title, subtitle) = (file.title, file.subtitle);
    let icon = file_kind_icon(&file.kind);
    view! {
        <div class=class>
            {icon}
            <div class="mews2-tile-title">{title}</div>
            <div class="mews2-tile-sub">{subtitle}</div>
        </div>
    }
}

/// Library, Files tab (c29): header with the System Files folder pill,
/// Files/Media toggle with Files selected, thumbnail grid of small cards
/// with file-type icons. `on_navigate` is forwarded to the drawer; see
/// `NavDrawer`.
#[component]
pub fn LibraryFilesTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let files = sample_library_files();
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
                {files.into_iter().map(|f| view! { <LibraryTile file=f /> }).collect_view()}
            </div>
        </div>
    }
}

/// Library, Media tab, empty state (c30): Media selected, a real
/// empty-state message instead of blank placeholder tiles.
#[component]
pub fn LibraryMediaTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (files_selected, set_files_selected) = signal(false);
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <TabHeader on_navigate=on_navigate />
            <h1 class="mews2-heading">"Library"</h1>
            <FilesMediaToggle files_selected set_files_selected />
            <div class="mews2-empty-state" role="status">
                <div class="mews2-empty-title">"No media yet"</div>
                <div class="mews2-empty-sub">
                    "Photos and videos you save will show up here."
                </div>
            </div>
        </div>
    }
}

/// Library, Files tab, loading state (c31): Files selected, a spinner in
/// the center of an otherwise empty screen.
#[component]
pub fn LibraryLoadingTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (files_selected, set_files_selected) = signal(true);
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <TabHeader on_navigate=on_navigate />
            <h1 class="mews2-heading">"Library"</h1>
            <FilesMediaToggle files_selected set_files_selected />
            <div class="mews2-spinner-wrap" role="status" aria-label="Loading">
                <div class="mews2-spinner"></div>
            </div>
        </div>
    }
}

/// The full Library tab: Files and Media toggle switching between the
/// grid, the empty Media state, and the loading state. `on_navigate` is
/// forwarded to the drawer; see `NavDrawer`.
#[component]
pub fn LibraryTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (files_selected, set_files_selected) = signal(true);
    let (loading, _) = signal(false);
    let files = sample_library_files();
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <TabsStyles />
            <TabHeader on_navigate=on_navigate />
            <h1 class="mews2-heading">"Library"</h1>
            <FilesMediaToggle files_selected set_files_selected />
            {move || {
                if loading.get() {
                    view! {
                        <div class="mews2-spinner-wrap" role="status" aria-label="Loading">
                            <div class="mews2-spinner"></div>
                        </div>
                    }
                        .into_any()
                } else if files_selected.get() {
                    view! {
                        <div class="mews2-grid">
                            {files
                                .clone()
                                .into_iter()
                                .map(|f| view! { <LibraryTile file=f /> })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                } else {
                    view! {
                        <div class="mews2-empty-state" role="status">
                            <div class="mews2-empty-title">"No media yet"</div>
                            <div class="mews2-empty-sub">
                                "Photos and videos you save will show up here."
                            </div>
                        </div>
                    }
                        .into_any()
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
/// dots right. Tapping the checkbox completes the goal.
#[component]
fn GoalRow(
    goal: Goal,
    show_subtitles: ReadSignal<bool>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let (done, set_done) = signal(goal.done);
    let (menu_open, set_menu_open) = signal(false);
    let id = goal.id;
    let (title, subtitle) = (goal.title, goal.subtitle);
    view! {
        <div>
            <div class="mews2-goal-row">
                <button
                    type="button"
                    class="mews2-checkbox"
                    aria-checked=move || done.get()
                    aria-label=format!("Complete {}", title)
                    on:click=move |_| {
                        set_done.update(|d| *d = !*d);
                        on_toggle.run(id);
                    }
                >
                    {move || if done.get() { "✓" } else { "" }}
                </button>
                <div class="mews2-goal-body">
                    <div class="mews2-goal-title">{title}</div>
                    {move || {
                        if show_subtitles.get() {
                            view! { <div class="mews2-goal-sub">{subtitle}</div> }.into_any()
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
                            items=&["Edit goal", "Mark complete", "Delete goal"]
                            on_close=Callback::new(move |_| set_menu_open.set(false))
                        />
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
#[component]
pub fn GoalsTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let goals = sample_goals();
    let total_goals = goals.len();
    let (show_subtitles, set_show_subtitles) = signal(true);
    let (show_first, set_show_first) = signal(GoalsShowFirst::Tracking);
    let (menu_open, set_menu_open) = signal(false);
    let (drawer_open, set_drawer_open) = signal(false);
    let show_more = goals_show_more();
    let on_toggle = Callback::new(|_: &'static str| {});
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
                let visible = if show_more.get() { total_goals } else { total_goals.min(4) };
                goals
                    .clone()
                    .into_iter()
                    .take(visible)
                    .map(|g| {
                        view! { <GoalRow goal=g show_subtitles on_toggle /> }
                    })
                    .collect_view()
            }}
            {move || {
                let visible = if show_more.get() { total_goals } else { total_goals.min(4) };
                if visible < total_goals {
                    view! {
                        <button
                            type="button"
                            class="mews2-show-more"
                            on:click=move |_| show_more.update(|s| *s = !*s)
                        >
                            "⋮⋮ "
                            {move || if show_more.get() { "Show fewer" } else { "Show 6 more" }}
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
            {GOAL_CATEGORIES
                .iter()
                .map(|cat| {
                    view! {
                        <div class="mews2-cat-row">
                            <span class="mews2-cat-icon" aria-hidden="true"></span>
                            <span>{*cat}</span>
                            <button type="button" class="mews2-cat-plus" aria-label=format!(
                                "Create a {} goal",
                                cat,
                            )>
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
#[component]
fn IdeaCard(idea: Idea, on_select: Callback<Idea>) -> impl IntoView {
    let for_click = idea.clone();
    let for_key = idea.clone();
    let (icon, title, body) = (idea.icon, idea.title, idea.body);
    view! {
        <div
            class="mews2-idea-card"
            role="button"
            tabindex="0"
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
#[component]
pub fn IdeasTab(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let ideas = sample_ideas();
    let (selected, set_selected) = signal::<Option<Idea>>(None);
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="mews2-tabs">
            <TabsStyles />
            <TabHeader on_navigate=on_navigate />
            {move || match selected.get() {
                Some(idea) => {
                    let (icon, title, body) = (idea.icon, idea.title, idea.body);
                    view! {
                        <div>
                            <button
                                type="button"
                                class="mews2-detail-back"
                                on:click=move |_| set_selected.set(None)
                            >
                                "‹ Back"
                            </button>
                            <div class="mews2-idea-emoji"><IdeaIcon kind=icon /></div>
                            <h1 class="mews2-detail-title">{title}</h1>
                            <p class="mews2-detail-body">{body}</p>
                        </div>
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <div>
                            <h1 class="mews2-heading">"Ideas"</h1>
                            {ideas
                                .clone()
                                .into_iter()
                                .map(|i| {
                                    let idea = i.clone();
                                    view! {
                                        <IdeaCard
                                            idea=i
                                            on_select=Callback::new(move |_| {
                                                set_selected.set(Some(idea.clone()))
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
