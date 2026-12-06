//! Status screen: the screen shown when the user taps the avatar.
//!
//! Captures c40-c44 (Muse v18.3.0, iPhone 17 Pro, dark theme):
//!   c40 Activity, c41 Approvals history, c42 Browser tasks,
//!   c43 Identity (SOUL / MEMORY cards), c44 Email.
//! Common header on all five tabs: X top left, share icon top right,
//! Cobalt avatar with pencil edit badge, name "Cobalt", green
//! lightning "Connected", then the five-icon tab pill.
//!
//! The rows below are the sample data visible in the captures, kept as
//! constants so the screen renders exactly like the captures until the
//! API layer wires in live data.

use crate::components::{Card, ListRow, Pill, TabPill};
use leptos::prelude::*;

/// The five status tabs, in the order of the tab pill.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StatusTab {
    Activity,
    Approvals,
    BrowserTasks,
    Identity,
    Email,
}

/// One scheduled-task activity row (c40).
#[derive(Clone, Debug)]
pub struct ActivityItem {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub time: &'static str,
}

/// Sample activity rows visible in c40. The header says 6 scheduled
/// tasks; only 5 rows fit in the captured frame.
pub const SAMPLE_ACTIVITY: &[ActivityItem] = &[
    ActivityItem {
        title: "Analyze workspace screenshots",
        subtitle: "Updated MASTER.xml with Settings round three details",
        time: "8:00am",
    },
    ActivityItem {
        title: "Remove blueprint wording",
        subtitle: "Removed blueprint wording from booth",
        time: "7:57am",
    },
    ActivityItem {
        title: "Remove colorful blueprint wording",
        subtitle: "Closing build after removing colorful wording",
        time: "7:57am",
    },
    ActivityItem {
        title: "Analyze workspace media",
        subtitle: "Analyzed workspace media and updated connector list",
        time: "7:56am",
    },
    ActivityItem {
        title: "Complete connector list and edit UI shape",
        subtitle: "Completed connector list and edited UI shape",
        time: "7:55am",
    },
];

/// Icon kind for an approvals history row (c41).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ApprovalIcon {
    /// White rounded square with an "S" (a space share).
    Space,
    /// Globe (a browser credential fill).
    Browser,
}

/// One approvals history row (c41). Approvals history lists past
/// decisions with outcome and age, not only pending approvals.
#[derive(Clone, Debug)]
pub struct ApprovalItem {
    pub icon: ApprovalIcon,
    pub title: &'static str,
    pub body: &'static str,
    pub outcome: &'static str,
    pub age: &'static str,
}

/// Sample approvals rows visible in c41.
pub const SAMPLE_APPROVALS: &[ApprovalItem] = &[
    ApprovalItem {
        icon: ApprovalIcon::Space,
        title: "Share \u{201c}Two Story House Framing Model\u{201d}?",
        body: "This shares the approved version using the access shown below. Later code changes req\u{2026}",
        outcome: "Approved sharing",
        age: "2h ago",
    },
    ApprovalItem {
        icon: ApprovalIcon::Browser,
        title: "Fill saved credentials in Browser",
        body: "This lets Cobalt fill saved credentials for \u{201c}https://airforcefilterdemo.vercel.app\u{201d}.",
        outcome: "Allowed once",
        age: "2h ago",
    },
    ApprovalItem {
        icon: ApprovalIcon::Space,
        title: "Share \u{201c}Two Story House Framing Model\u{201d}?",
        body: "This shares the approved version using the access shown below. Later code changes req\u{2026}",
        outcome: "Approved sharing",
        age: "3h ago",
    },
    ApprovalItem {
        icon: ApprovalIcon::Space,
        title: "Share \u{201c}Two Story House Framing Model\u{201d}?",
        body: "This shares the approved version using the access shown below. Later code changes req\u{2026}",
        outcome: "Approved sharing",
        age: "9h ago",
    },
    ApprovalItem {
        icon: ApprovalIcon::Space,
        title: "Share \u{201c}Two Story House Framing Model\u{201d}?",
        body: "This shares the approved version using the access shown below. Later code changes req\u{2026}",
        outcome: "Approved sharing",
        age: "11h ago",
    },
];

/// One browser task row (c42).
#[derive(Clone, Debug)]
pub struct BrowserTaskItem {
    pub title: &'static str,
    pub domain: &'static str,
}

/// Sample browser task visible in c42.
pub const SAMPLE_BROWSER_TASKS: &[BrowserTaskItem] = &[BrowserTaskItem {
    title: "Browser",
    domain: "motdhvacr.vercel.app",
}];

/// Renders the stylesheet for the status screen, following the
/// `TabsStyles` pattern: one inline `<style>` block, so the screen is
/// self-contained and needs no external CSS file.
///
/// The assembled app (`ui/app`) loads only its own `style.css`, which
/// carries zero `.mews-status` rules; the status rules used to live only
/// in this crate's standalone-demo `index.html`, so the screen rendered
/// completely unstyled in the live app (F1: unstyled SVGs and the avatar
/// placeholder blew up to viewport size and hid all content). These
/// rules are copied verbatim from that `index.html`, plus scoped base
/// rules and size caps: every graphic is capped (avatar 150px, badge
/// 48px, header/tab icons 28px, email icon 96px), the avatar wrap stays
/// at `z-index: 0`, and the header, name, connected line and body sit
/// at `z-index: 1` above it, so content renders above the graphics on
/// all five tabs.
///
/// Fix pass 8 (Dec 6, 2026): the Email tab's empty state used
/// `padding-top: 25vh`, which pushed the "Create an email" pill below
/// the fold so only its top half showed above the bottom navbar.
/// `8vh` leaves the whole empty state, pill included, visible at rest
/// on a phone viewport; the same value is in this crate's
/// standalone-demo `index.html`.
#[component]
pub fn StatusStyles() -> impl IntoView {
    view! {
        <style>
            ".mews-status{max-width:480px;margin:0 auto;padding:20px 20px 40px;position:relative;isolation:isolate;background:#000;color:#fff;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif}
            .mews-status *{box-sizing:border-box}
            .mews-status button{font:inherit;color:inherit;background:none;border:none;cursor:pointer}
            .mews-status svg{display:block;max-width:100%;transform:none}
            .mews-status img{max-width:100%;transform:none}
            .mews-status-header,.mews-status-name,.mews-status-connected,.mews-status-body{position:relative;z-index:1}
            .mews-pill{display:inline-flex;align-items:center;justify-content:center;gap:8px;background:#1c1c1e;color:#fff;border-radius:999px;padding:12px 20px;font-weight:600}
            .mews-pill svg{width:20px;height:20px}
            .mews-toggle{width:52px;height:32px;border-radius:999px;background:#3a3a3c;position:relative;flex:none;transition:background .15s}
            .mews-toggle.on{background:#0a84ff}
            .mews-toggle-knob{position:absolute;top:2px;left:2px;width:28px;height:28px;border-radius:50%;background:#fff;transition:left .15s;box-shadow:0 2px 6px rgba(0,0,0,.4)}
            .mews-toggle.on .mews-toggle-knob{left:22px}
            .mews-list-row{display:flex;align-items:flex-start;gap:16px;padding:16px 0}
            .mews-list-row-icon{flex:none;width:56px;height:56px;border-radius:50%;background:#6b6b78;color:#fff;display:flex;align-items:center;justify-content:center;font-size:26px;font-weight:700}
            .mews-list-row-text{display:flex;flex-direction:column;gap:4px;min-width:0}
            .mews-list-row-title{font-size:19px;font-weight:600;line-height:1.3}
            .mews-list-row-subtitle{font-size:17px;color:#8e8e93;line-height:1.35}
            .mews-list-row-meta{font-size:17px;color:#8e8e93}
            .mews-list-row-chevron{margin-left:auto;font-size:28px;color:#8e8e93;line-height:1}
            .mews-list-row.danger .mews-list-row-title{color:#ff453a}
            .mews-card{background:#1c1c1e;border-radius:20px;padding:20px}
            .mews-tab-pill{display:flex;background:#1c1c1e;border-radius:999px;padding:6px;gap:4px}
            .mews-tab-pill-button{flex:1;display:flex;align-items:center;justify-content:center;padding:12px 0;border-radius:999px;color:#fff}
            .mews-tab-pill-button svg{width:28px;height:28px}
            .mews-tab-pill-button.selected{background:#2c2c2e}
            .mews-status-header{display:flex;align-items:flex-start;justify-content:space-between}
            .mews-status-icon-button{width:56px;height:56px;border-radius:50%;background:#1c1c1e;display:flex;align-items:center;justify-content:center}
            .mews-status-icon-button svg{width:28px;height:28px}
            .mews-status-avatar-wrap{position:relative;width:150px;height:150px;z-index:0}
            .mews-status-avatar{width:150px;height:150px;border-radius:50%;object-fit:cover;background:#1c1c1e}
            .mews-status-avatar-placeholder{display:flex;align-items:center;justify-content:center;font-size:64px;font-weight:700}
            .mews-status-avatar-badge{position:absolute;right:0;bottom:6px;width:48px;height:48px;border-radius:50%;background:#1c1c1e;border:2px solid #000;display:flex;align-items:center;justify-content:center}
            .mews-status-avatar-badge svg{width:24px;height:24px}
            .mews-status-name{text-align:center;font-size:36px;font-weight:700;margin-top:20px}
            .mews-status-connected{display:flex;align-items:center;justify-content:center;gap:8px;font-size:20px;margin-top:8px;color:#fff}
            .mews-status-lightning{width:28px;height:28px;border-radius:50%;background:#30d158;color:#000;display:inline-flex;align-items:center;justify-content:center}
            .mews-status-lightning svg{width:18px;height:18px}
            .mews-status .mews-tab-pill{margin-top:28px}
            .mews-status-body{margin-top:40px}
            .mews-status-section-head{display:flex;align-items:center;justify-content:space-between;width:100%;font-size:22px;font-weight:600;padding:8px 0}
            .mews-status-section-title{font-size:22px;font-weight:600;margin:24px 0 8px}
            .mews-status-chevron{font-size:22px;color:#fff}
            .mews-status-add-button{width:44px;height:44px;border-radius:50%;background:#1c1c1e;font-size:28px;line-height:1}
            .mews-status-list{display:flex;flex-direction:column}
            .mews-identity-head{display:flex;justify-content:space-between;align-items:flex-start}
            .mews-identity-name{font-size:32px;font-weight:700}
            .mews-identity-vibe{font-size:18px;color:#8e8e93;margin-top:6px}
            .mews-identity-label{font-size:15px;font-weight:700;letter-spacing:.08em;color:#8e8e93;margin-top:20px}
            .mews-identity-toggle{flex:none;width:56px;height:56px;border-radius:50%;background:#2c2c2e;position:relative}
            .mews-identity-toggle::after{content:\"\";position:absolute;inset:0;margin:auto;width:22px;height:22px;border-radius:50%;background:#fff}
            .mews-identity-edit{width:100%;margin-top:44px;background:#2c2c2e;padding:16px;font-size:18px}
            .mews-identity-cards{display:flex;gap:16px;margin-top:24px}
            .mews-identity-card{flex:1;aspect-ratio:1;display:flex;flex-direction:column;padding:20px}
            .mews-identity-card-soul{background:linear-gradient(135deg,#7b5ea7,#a06bb8 55%,#c07fc0)}
            .mews-identity-card-memory{background:linear-gradient(135deg,#0a8a3a,#22c55e 55%,#4ade80)}
            .mews-identity-card-title{font-size:28px;font-weight:800;letter-spacing:.02em}
            .mews-identity-card-care{font-size:13px;font-weight:700;letter-spacing:.12em;color:rgba(255,255,255,.75);margin-top:6px}
            .mews-identity-card-foot{margin-top:auto;display:flex;justify-content:space-between;align-items:center;font-size:18px;color:rgba(255,255,255,.85)}
            .mews-email{display:flex;flex-direction:column;align-items:center;text-align:center;padding-top:8vh}
            .mews-email-icon svg{width:96px;height:96px}
            .mews-email-title{font-size:24px;font-weight:700;margin-top:28px}
            .mews-email-body{font-size:18px;color:#8e8e93;margin-top:10px}
            .mews-email-create{background:#0a84ff;margin-top:28px;padding:16px 32px;font-size:18px}
            "
        </style>
    }
}

/// The status screen. `avatar_src` is the avatar image URL; when empty
/// a placeholder circle is rendered instead. `on_close` and `on_share`
/// are the X and share button actions.
#[component]
pub fn StatusScreen(
    #[prop(default = "")] avatar_src: &'static str,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional)] on_share: Option<Callback<()>>,
    /// Approvals history rows. When the caller passes a signal (the
    /// assembled app does), the Approvals tab reads it live, so a
    /// decision made on the chat approval card appears in history.
    /// When absent (standalone demo), it seeds from SAMPLE_APPROVALS.
    #[prop(optional)] approvals: Option<RwSignal<Vec<ApprovalItem>>>,
) -> impl IntoView {
    let tab = RwSignal::new(StatusTab::Activity);
    let approvals =
        approvals.unwrap_or_else(|| RwSignal::new(SAMPLE_APPROVALS.to_vec()));
    view! {
        <div class="mews-status">
            <StatusStyles />
            <header class="mews-status-header">
                <button
                    type="button"
                    class="mews-status-icon-button"
                    aria-label="Close"
                    on:click=move |_| {
                        if let Some(cb) = on_close { cb.run(()); }
                    }
                >
                    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
                </button>
                <div class="mews-status-avatar-wrap">
                    {if avatar_src.is_empty() {
                        view! { <div class="mews-status-avatar mews-status-avatar-placeholder">"C"</div> }.into_any()
                    } else {
                        view! { <img class="mews-status-avatar" src=avatar_src alt="Cobalt avatar" /> }.into_any()
                    }}
                    <span class="mews-status-avatar-badge" aria-label="Edit avatar">
                        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 20l4.5-1L20 7.5a2.1 2.1 0 0 0-3-3L5.5 16 4 20z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg>
                    </span>
                </div>
                <button
                    type="button"
                    class="mews-status-icon-button"
                    aria-label="Share"
                    on:click=move |_| {
                        if let Some(cb) = on_share { cb.run(()); }
                    }
                >
                    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 15V3M7 8l5-5 5 5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 12v7a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-7" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
                </button>
            </header>
            <h1 class="mews-status-name">"Cobalt"</h1>
            <p class="mews-status-connected">
                <span class="mews-status-lightning" aria-hidden="true">
                    <svg viewBox="0 0 24 24"><path d="M13 2L4 14h6l-1 8 9-12h-6l1-8z" fill="currentColor"/></svg>
                </span>
                "Connected"
            </p>
            <TabPill tab=tab />
            <div class="mews-status-body">
                {move || match tab.get() {
                    StatusTab::Activity => view! { <ActivityTab /> }.into_any(),
                    StatusTab::Approvals => view! { <ApprovalsTab approvals=approvals /> }.into_any(),
                    StatusTab::BrowserTasks => view! { <BrowserTasksTab /> }.into_any(),
                    StatusTab::Identity => view! { <IdentityTab /> }.into_any(),
                    StatusTab::Email => view! { <EmailTab /> }.into_any(),
                }}
            </div>
        </div>
    }
}

/// Activity tab (c40): scheduled task count, Today section, rows.
#[component]
fn ActivityTab() -> impl IntoView {
    let expanded = RwSignal::new(true);
    view! {
        <section aria-label="Activity">
            <button
                type="button"
                class="mews-status-section-head"
                on:click=move |_| expanded.set(!expanded.get())
            >
                <span>"6 scheduled tasks"</span>
                <span class="mews-status-chevron">{move || if expanded.get() { "\u{2303}" } else { "\u{2304}" }}</span>
            </button>
            <h2 class="mews-status-section-title">"Today"</h2>
            <div class="mews-status-list">
                {SAMPLE_ACTIVITY.iter().map(|item| {
                    view! {
                        <ListRow
                            title=item.title
                            subtitle=item.subtitle
                            meta=item.time
                            icon="\u{2687}".to_string()
                        />
                    }
                }).collect::<Vec<_>>()}
            </div>
        </section>
    }
}

/// Approvals tab (c41): history of past decisions, outcome and age.
/// Reads the rows live from the signal, newest first, so a decision
/// made in chat shows up here without a reload.
#[component]
fn ApprovalsTab(approvals: RwSignal<Vec<ApprovalItem>>) -> impl IntoView {
    view! {
        <section aria-label="Approvals history">
            <h2 class="mews-status-section-title">"Approvals history"</h2>
            <div class="mews-status-list">
                {move || approvals.get().into_iter().map(|item| {
                    let icon = match item.icon {
                        ApprovalIcon::Space => "S".to_string(),
                        ApprovalIcon::Browser => "\u{1f310}".to_string(),
                    };
                    let meta = format!("{} \u{b7} {}", item.outcome, item.age);
                    view! {
                        <ListRow
                            title=item.title
                            subtitle=item.body
                            meta=meta
                            icon=icon
                        />
                    }
                }).collect::<Vec<_>>()}
            </div>
        </section>
    }
}

/// Browser tasks tab (c42): task count, plus button, task rows.
#[component]
fn BrowserTasksTab() -> impl IntoView {
    view! {
        <section aria-label="Browser tasks">
            <div class="mews-status-section-head">
                <span>"1 browser task"</span>
                <button type="button" class="mews-status-add-button" aria-label="New browser task">"+"</button>
            </div>
            <div class="mews-status-list">
                {SAMPLE_BROWSER_TASKS.iter().map(|item| {
                    view! {
                        <ListRow
                            title=item.title
                            subtitle=item.domain
                            icon="\u{1f310}".to_string()
                        />
                    }
                }).collect::<Vec<_>>()}
            </div>
        </section>
    }
}

/// Identity tab (c43): name, vibe, Edit pill, SOUL and MEMORY cards.
#[component]
fn IdentityTab() -> impl IntoView {
    view! {
        <section aria-label="Identity">
            <div class="mews-identity-head">
                <div>
                    <h2 class="mews-identity-name">"Cobalt"</h2>
                    <p class="mews-identity-vibe">"truthful, blunt, friendly."</p>
                    <p class="mews-identity-label">"VIBE"</p>
                    <p class="mews-identity-vibe">"truthful, blunt, friendly."</p>
                </div>
                <span class="mews-identity-toggle" aria-hidden="true"></span>
            </div>
            <Pill class="mews-identity-edit">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 20l4.5-1L20 7.5a2.1 2.1 0 0 0-3-3L5.5 16 4 20z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg>
                "Edit"
            </Pill>
            <div class="mews-identity-cards">
                <Card class="mews-identity-card mews-identity-card-soul">
                    <span class="mews-identity-card-title">"SOUL"</span>
                    <span class="mews-identity-card-care">"ACCESS WITH CARE"</span>
                    <span class="mews-identity-card-foot">
                        <span>"10.10.26"</span>
                        <span aria-hidden="true">"\u{2764}"</span>
                    </span>
                </Card>
                <Card class="mews-identity-card mews-identity-card-memory">
                    <span class="mews-identity-card-title">"MEMORY"</span>
                    <span class="mews-identity-card-care">"ACCESS WITH CARE"</span>
                    <span class="mews-identity-card-foot">
                        <span>"12.05.26"</span>
                        <span aria-hidden="true">"\u{1f4ac}"</span>
                    </span>
                </Card>
            </div>
        </section>
    }
}

/// Email tab (c44): empty state with a Create an email action.
#[component]
fn EmailTab() -> impl IntoView {
    view! {
        <section class="mews-email" aria-label="Email">
            <span class="mews-email-icon" aria-hidden="true">
                <svg viewBox="0 0 64 64"><rect x="8" y="18" width="48" height="32" rx="6" fill="#f5d9a8"/><path d="M8 22l24 16 24-16" fill="none" stroke="#a67c52" stroke-width="3" stroke-linejoin="round"/><circle cx="48" cy="14" r="8" fill="#c96f5a"/><path d="M48 9v5M45.5 12h5" stroke="#fff" stroke-width="2" stroke-linecap="round"/></svg>
            </span>
            <h2 class="mews-email-title">"Give Cobalt an email address"</h2>
            <p class="mews-email-body">"Cobalt doesn't have an email address yet"</p>
            <Pill class="mews-email-create">"Create an email"</Pill>
        </section>
    }
}
