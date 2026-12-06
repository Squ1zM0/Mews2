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
                       Front view phone check and Muse share approval still pending.",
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
    pub emoji: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

pub fn sample_ideas() -> Vec<Idea> {
    vec![
        Idea {
            id: "etsy-shipping",
            emoji: "📦",
            title: "I can draft your Etsy holiday shipping notice",
            body: "From the 2026 USPS Christmas cutoffs, so your buyers know \
                   the last day to order.",
        },
        Idea {
            id: "13th-ball",
            emoji: "🎭",
            title: "Card your agreed 13th Ball elderly role",
            body: "Linked to Kell. $3 a line, $75 minimum.",
        },
        Idea {
            id: "file-agent",
            emoji: "🗂️",
            title: "Get your stalled file agent filing again",
            body: "Restart the stalled file agent and clear the eight pending \
                   _Trash recreates.",
        },
        Idea {
            id: "accutrol-newsletter",
            emoji: "✉️",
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
            ".mews2-tabs{--bg:#000;--surface:#1c1c1e;--surface2:#2c2c2e;--text:#fff;--muted:#8e8e93;--green:#30d158;--blue:#0a84ff;background:var(--bg);color:var(--text);font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;min-height:100vh;padding:0 16px 120px;box-sizing:border-box}
            .mews2-tabs *{box-sizing:border-box}
            .mews2-header{display:flex;align-items:flex-start;justify-content:space-between;padding:12px 0 8px}
            .mews2-icon-btn{width:48px;height:48px;border-radius:50%;background:var(--surface);border:1px solid #333;color:var(--text);font-size:22px;display:flex;align-items:center;justify-content:center;cursor:pointer}
            .mews2-avatar-wrap{display:flex;flex-direction:column;align-items:center;gap:0}
            .mews2-avatar{width:96px;height:96px;border-radius:50%;background:linear-gradient(135deg,#3a3a3c,#636366);display:flex;align-items:center;justify-content:center;font-size:44px;border:1px solid #333}
            .mews2-avatar-name{margin-top:-14px;background:var(--surface);border:1px solid #333;border-radius:999px;padding:6px 18px;font-size:17px;font-weight:600}
            .mews2-folder-pill{display:flex;align-items:center;gap:10px;background:var(--surface);border:1px solid #333;border-radius:999px;padding:14px 22px;font-size:19px;font-weight:600}
            .mews2-toggle{display:flex;background:var(--surface);border-radius:999px;padding:4px;margin:16px 0;overflow:hidden}
            .mews2-toggle button{flex:1;border:0;background:transparent;color:var(--text);font-size:19px;font-weight:600;padding:12px 0;border-radius:999px;cursor:pointer}
            .mews2-toggle button[aria-pressed='true']{background:var(--surface2)}
            .mews2-grid{display:grid;grid-template-columns:repeat(3,1fr);gap:2px;background:#000}
            .mews2-tile{aspect-ratio:1;background:var(--surface);border-radius:12px;overflow:hidden;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:8px;gap:4px}
            .mews2-tile-plan{background:#f5f5f7;color:#111}
            .mews2-tile-flash{background:#fff;color:#1d3fbf}
            .mews2-tile-shot{background:#1c1c1e;color:#a1a1a6}
            .mews2-tile-title{font-size:15px;font-weight:700;line-height:1.2}
            .mews2-tile-sub{font-size:12px;color:var(--muted)}
            .mews2-tile-plan .mews2-tile-sub,.mews2-tile-flash .mews2-tile-sub{color:#555}
            .mews2-empty-grid{display:grid;grid-template-columns:repeat(3,1fr);gap:2px}
            .mews2-empty-tile{aspect-ratio:1;background:var(--surface);border-radius:12px}
            .mews2-spinner-wrap{flex:1;display:flex;align-items:center;justify-content:center;min-height:50vh}
            .mews2-spinner{width:32px;height:32px;border-radius:50%;border:3px solid #3a3a3c;border-top-color:#8e8e93;animation:mews2-spin 1s linear infinite}
            @keyframes mews2-spin{to{transform:rotate(360deg)}}
            .mews2-heading{font-size:34px;font-weight:700;margin:24px 0 8px}
            .mews2-tracking{display:flex;align-items:center;gap:10px;color:var(--green);font-size:20px;font-weight:600;margin:12px 0 20px}
            .mews2-tracking .dot{width:12px;height:12px;border-radius:50%;background:var(--green)}
            .mews2-goal-row{display:flex;gap:14px;padding:16px 0;border-bottom:1px solid #1c1c1e;align-items:flex-start}
            .mews2-checkbox{width:28px;height:28px;min-width:28px;border-radius:8px;border:2px solid #555;background:transparent;cursor:pointer;display:flex;align-items:center;justify-content:center;color:var(--text);font-size:18px;margin-top:2px}
            .mews2-checkbox[aria-checked='true']{background:var(--green);border-color:var(--green);color:#000}
            .mews2-goal-body{flex:1}
            .mews2-goal-title{font-size:19px;font-weight:600;line-height:1.3}
            .mews2-goal-sub{font-size:16px;color:var(--muted);line-height:1.4;margin-top:4px}
            .mews2-dots{border:0;background:transparent;color:var(--muted);font-size:22px;cursor:pointer;padding:0 4px}
            .mews2-show-more{display:flex;align-items:center;gap:12px;color:var(--muted);font-size:18px;padding:18px 0;background:transparent;border:0;cursor:pointer}
            .mews2-create-title{font-size:22px;font-weight:700;margin:24px 0 6px}
            .mews2-create-sub{font-size:17px;color:var(--muted);line-height:1.45}
            .mews2-cat-row{display:flex;align-items:center;gap:14px;padding:16px 0;font-size:19px}
            .mews2-cat-icon{width:28px;text-align:center;color:var(--muted)}
            .mews2-cat-plus{margin-left:auto;border:0;background:transparent;color:var(--muted);font-size:26px;cursor:pointer}
            .mews2-filter-backdrop{position:fixed;inset:0;background:rgba(0,0,0,.55);z-index:10}
            .mews2-filter-card{position:fixed;top:96px;right:16px;left:96px;background:var(--surface);border:1px solid #333;border-radius:24px;padding:8px 20px;z-index:11}
            .mews2-filter-row{display:flex;align-items:center;gap:12px;width:100%;background:transparent;border:0;color:var(--text);font-size:19px;padding:16px 0;cursor:pointer;text-align:left}
            .mews2-filter-row .check{width:24px;color:var(--text)}
            .mews2-filter-row .radio{width:24px;height:24px;border-radius:50%;border:2px solid var(--muted);display:inline-block}
            .mews2-filter-row[aria-checked='true'] .radio{border-color:var(--text);background:radial-gradient(circle,var(--text) 0 6px,transparent 7px)}
            .mews2-filter-grey{color:var(--muted)}
            .mews2-filter-div{height:1px;background:#333;margin:4px 0}
            .mews2-idea-card{display:flex;gap:14px;padding:18px 0;border-bottom:1px solid #1c1c1e;align-items:flex-start;cursor:pointer}
            .mews2-idea-emoji{font-size:30px;line-height:1.2}
            .mews2-idea-title{font-size:19px;font-weight:700;line-height:1.3}
            .mews2-idea-body{font-size:16px;color:var(--muted);line-height:1.4;margin-top:4px}
            .mews2-navbar{position:fixed;left:16px;right:16px;bottom:16px;background:var(--surface);border:1px solid #333;border-radius:999px;display:flex;justify-content:space-around;padding:10px 8px;z-index:5}
            .mews2-navbar button{border:0;background:transparent;color:var(--text);font-size:24px;width:56px;height:44px;border-radius:999px;cursor:pointer;display:flex;align-items:center;justify-content:center}
            .mews2-navbar button[aria-current='true']{background:var(--surface2)}
            "
        </style>
    }
}

// ---------------------------------------------------------------------------
// Small shared components (local to this crate).
// ---------------------------------------------------------------------------

/// Bottom navbar, five icons only, no labels. The active tab gets the
/// lighter pill behind it, matching c29-c34.
#[component]
pub fn TabBar(
    /// Which tab is selected: "chat", "library", "ideas", "goals".
    active: &'static str,
) -> impl IntoView {
    let tabs: [(&str, &str); 5] = [
        ("chat", "💬"),
        ("library", "🗂️"),
        ("ideas", "💡"),
        ("goals", "☑️"),
        ("spaces", "🔲"),
    ];
    view! {
        <nav class="mews2-navbar" aria-label="Tabs">
            {tabs
                .iter()
                .map(|(key, icon)| {
                    let current = *key == active;
                    view! {
                        <button type="button" aria-current=current aria-label=*key>
                            {*icon}
                        </button>
                    }
                })
                .collect_view()}
        </nav>
    }
}

/// Header for the tab screens: hamburger left, Cobalt avatar and name
/// centered, three-dots right. Matches c30, c31, c33, c34.
#[component]
pub fn TabHeader() -> impl IntoView {
    view! {
        <header class="mews2-header">
            <button type="button" class="mews2-icon-btn" aria-label="Menu">"☰"</button>
            <div class="mews2-avatar-wrap">
                <div class="mews2-avatar" aria-label="Cobalt avatar">"🧑‍🚀"</div>
                <div class="mews2-avatar-name">"Cobalt"</div>
            </div>
            <button type="button" class="mews2-icon-btn" aria-label="More options">"⋯"</button>
        </header>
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

/// One tile of the Files grid.
#[component]
fn LibraryTile(file: LibraryFile) -> impl IntoView {
    let class = match file.kind {
        LibraryFileKind::Featured => "mews2-tile",
        LibraryFileKind::Plan => "mews2-tile mews2-tile-plan",
        LibraryFileKind::Flashcard => "mews2-tile mews2-tile-flash",
        LibraryFileKind::Screenshot => "mews2-tile mews2-tile-shot",
    };
    let (title, subtitle) = (file.title, file.subtitle);
    view! {
        <div class=class>
            <div class="mews2-tile-title">{title}</div>
            <div class="mews2-tile-sub">{subtitle}</div>
        </div>
    }
}

/// Library, Files tab (c29): header with the System Files folder pill,
/// Files/Media toggle with Files selected, 3-column thumbnail grid.
#[component]
pub fn LibraryFilesTab() -> impl IntoView {
    let files = sample_library_files();
    let (files_selected, set_files_selected) = signal(true);
    view! {
        <div class="mews2-tabs">
            <header class="mews2-header">
                <button type="button" class="mews2-icon-btn" aria-label="Menu">"☰"</button>
                <div class="mews2-avatar-wrap">
                    <div class="mews2-folder-pill">"📁 System Files"</div>
                    <div class="mews2-avatar" aria-label="Cobalt avatar">"🧑‍🚀"</div>
                    <div class="mews2-avatar-name">"Cobalt"</div>
                </div>
                <span style="width:48px"></span>
            </header>
            <FilesMediaToggle files_selected set_files_selected />
            <div class="mews2-grid">
                {files.into_iter().map(|f| view! { <LibraryTile file=f /> }).collect_view()}
            </div>
            <TabBar active="library" />
        </div>
    }
}

/// Library, Media tab, empty state (c30): Media selected, an empty
/// 3-column grid of dark placeholder tiles, nothing shown.
#[component]
pub fn LibraryMediaTab() -> impl IntoView {
    let placeholders = (0..12).collect::<Vec<_>>();
    let (files_selected, set_files_selected) = signal(false);
    view! {
        <div class="mews2-tabs">
            <TabHeader />
            <FilesMediaToggle files_selected set_files_selected />
            <div class="mews2-empty-grid">
                {placeholders
                    .into_iter()
                    .map(|_| view! { <div class="mews2-empty-tile"></div> })
                    .collect_view()}
            </div>
            <TabBar active="library" />
        </div>
    }
}

/// Library, Files tab, loading state (c31): Files selected, a spinner in
/// the center of an otherwise empty screen.
#[component]
pub fn LibraryLoadingTab() -> impl IntoView {
    let (files_selected, set_files_selected) = signal(true);
    view! {
        <div class="mews2-tabs">
            <TabHeader />
            <FilesMediaToggle files_selected set_files_selected />
            <div class="mews2-spinner-wrap" role="status" aria-label="Loading">
                <div class="mews2-spinner"></div>
            </div>
            <TabBar active="library" />
        </div>
    }
}

/// The full Library tab: Files and Media toggle switching between the
/// grid, the empty Media state, and the loading state.
#[component]
pub fn LibraryTab() -> impl IntoView {
    let (files_selected, set_files_selected) = signal(true);
    let (loading, _) = signal(false);
    let files = sample_library_files();
    let placeholders = (0..12).collect::<Vec<_>>();
    view! {
        <div class="mews2-tabs">
            <TabsStyles />
            <TabHeader />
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
                        <div class="mews2-empty-grid">
                            {placeholders
                                .clone()
                                .into_iter()
                                .map(|_| view! { <div class="mews2-empty-tile"></div> })
                                .collect_view()}
                        </div>
                    }
                        .into_any()
                }
            }}
            <TabBar active="library" />
        </div>
    }
}

// ---------------------------------------------------------------------------
// Goals tab (c32, c33).
// ---------------------------------------------------------------------------

/// What the Goals filter menu sorts by first. Matches c32: Tracking and
/// Goals are checkmark rows, Completed goals is a radio row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GoalsShowFirst {
    Tracking,
    Goals,
    Completed,
}

/// The three-dots filter menu over the Goals screen (c32). Rows in capture
/// order: Show subtitles (checked), Hide subtitles, divider, Show first
/// (grey), Tracking (checked), Goals, divider, Completed goals (radio).
#[component]
pub fn GoalsFilterMenu(
    show_subtitles: ReadSignal<bool>,
    set_show_subtitles: WriteSignal<bool>,
    show_first: ReadSignal<GoalsShowFirst>,
    set_show_first: WriteSignal<GoalsShowFirst>,
    on_close: Callback<()>,
) -> impl IntoView {
    let close = move |_| on_close.run(());
    view! {
        <div class="mews2-filter-backdrop" on:click=close></div>
        <div class="mews2-filter-card" role="menu" aria-label="Goals options">
            <button
                type="button"
                class="mews2-filter-row"
                role="menuitemcheckbox"
                aria-checked=move || show_subtitles.get()
                on:click=move |_| set_show_subtitles.set(true)
            >
                <span class="check">{move || if show_subtitles.get() { "✓" } else { "" }}</span>
                "Show subtitles"
            </button>
            <button
                type="button"
                class="mews2-filter-row"
                role="menuitemcheckbox"
                aria-checked=move || !show_subtitles.get()
                on:click=move |_| set_show_subtitles.set(false)
            >
                <span class="check">{move || if !show_subtitles.get() { "✓" } else { "" }}</span>
                "Hide subtitles"
            </button>
            <div class="mews2-filter-div"></div>
            <div class="mews2-filter-row mews2-filter-grey">"Show first"</div>
            <button
                type="button"
                class="mews2-filter-row"
                role="menuitemradio"
                aria-checked=move || show_first.get() == GoalsShowFirst::Tracking
                on:click=move |_| set_show_first.set(GoalsShowFirst::Tracking)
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
                on:click=move |_| set_show_first.set(GoalsShowFirst::Goals)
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
                on:click=move |_| set_show_first.set(GoalsShowFirst::Completed)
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
    let id = goal.id;
    let (title, subtitle) = (goal.title, goal.subtitle);
    view! {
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
            <button type="button" class="mews2-dots" aria-label="Goal options">"⋮"</button>
        </div>
    }
}

/// The Goals tab (c33), with the c32 filter menu. Heading Goals, green
/// dot and Tracking in green, goal rows, "Show 6 more", then "Create a
/// goal" with the category rows, each with a plus on the right.
#[component]
pub fn GoalsTab() -> impl IntoView {
    let goals = sample_goals();
    let (show_subtitles, set_show_subtitles) = signal(true);
    let (show_first, set_show_first) = signal(GoalsShowFirst::Tracking);
    let (menu_open, set_menu_open) = signal(false);
    let (show_more, set_show_more) = signal(false);
    let on_toggle = Callback::new(|_: &'static str| {});
    view! {
        <div class="mews2-tabs">
            <TabsStyles />
            <header class="mews2-header">
                <button type="button" class="mews2-icon-btn" aria-label="Menu">"☰"</button>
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
            <h1 class="mews2-heading">"Goals"</h1>
            <div class="mews2-tracking">
                <span class="dot"></span>
                "Tracking"
            </div>
            {goals
                .into_iter()
                .map(|g| {
                    view! { <GoalRow goal=g show_subtitles on_toggle /> }
                })
                .collect_view()}
            <button
                type="button"
                class="mews2-show-more"
                on:click=move |_| set_show_more.update(|s| *s = !*s)
            >
                "⋮⋮ " {move || if show_more.get() { "Show fewer" } else { "Show 6 more" }}
            </button>
            <div class="mews2-create-title">"Create a goal"</div>
            <p class="mews2-create-sub">
                "Pick a category, tell me a little about what you're after, and I'll build a personalized plan that evolves with you."
            </p>
            {GOAL_CATEGORIES
                .iter()
                .map(|cat| {
                    view! {
                        <div class="mews2-cat-row">
                            <span class="mews2-cat-icon">"○"</span>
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
            <TabBar active="goals" />
        </div>
    }
}

// ---------------------------------------------------------------------------
// Ideas tab (c34).
// ---------------------------------------------------------------------------

/// One idea card (c34): emoji icon left, bold title, grey body.
#[component]
fn IdeaCard(idea: Idea) -> impl IntoView {
    let (emoji, title, body) = (idea.emoji, idea.title, idea.body);
    view! {
        <div class="mews2-idea-card" role="button" tabindex="0">
            <div class="mews2-idea-emoji">{emoji}</div>
            <div>
                <div class="mews2-idea-title">{title}</div>
                <div class="mews2-idea-body">{body}</div>
            </div>
        </div>
    }
}

/// The Ideas tab (c34): heading Ideas, cards in capture order. Picking a
/// card is what starts the build; the agent has no dismiss tool.
#[component]
pub fn IdeasTab() -> impl IntoView {
    let ideas = sample_ideas();
    view! {
        <div class="mews2-tabs">
            <TabsStyles />
            <TabHeader />
            <h1 class="mews2-heading">"Ideas"</h1>
            {ideas.into_iter().map(|i| view! { <IdeaCard idea=i /> }).collect_view()}
            <TabBar active="ideas" />
        </div>
    }
}
