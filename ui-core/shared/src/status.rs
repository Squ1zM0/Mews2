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
        body: "This lets Muse fill saved credentials for \u{201c}https://airforcefilterdemo.vercel.app\u{201d}.",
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

/// The status screen. `avatar_src` is the avatar image URL; when empty
/// a placeholder circle is rendered instead. `on_close` and `on_share`
/// are the X and share button actions.
#[component]
pub fn StatusScreen(
    #[prop(default = "")] avatar_src: &'static str,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional)] on_share: Option<Callback<()>>,
) -> impl IntoView {
    let tab = RwSignal::new(StatusTab::Activity);
    view! {
        <div class="mews-status">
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
                    StatusTab::Approvals => view! { <ApprovalsTab /> }.into_any(),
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
#[component]
fn ApprovalsTab() -> impl IntoView {
    view! {
        <section aria-label="Approvals history">
            <h2 class="mews-status-section-title">"Approvals history"</h2>
            <div class="mews-status-list">
                {SAMPLE_APPROVALS.iter().map(|item| {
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
            <h2 class="mews-email-title">"Give your Muse an email address"</h2>
            <p class="mews-email-body">"Cobalt doesn't have an email address yet"</p>
            <Pill class="mews-email-create">"Create an email"</Pill>
        </section>
    }
}
