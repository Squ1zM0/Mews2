//! Status screen: the screen shown when the user taps the avatar.
//!
//! Captures c40-c44 (Muse v18.3.0, iPhone 17 Pro, dark theme):
//!   c40 Activity, c41 Approvals history, c42 Browser tasks,
//!   c43 Identity (SOUL / MEMORY cards), c44 Email.
//! Common header on all five tabs: X top left, share icon top right,
//! the two orchestrator avatars (NEMOUNON first, UNINIX second, decision
//! d23, fix pass 10) with their names beneath, green lightning
//! "Connected", then the five-icon tab pill.
//!
//! The rows below are the sample data visible in the captures, kept as
//! constants so the screen renders exactly like the captures until the
//! API layer wires in live data.

use crate::components::{Card, ListRow, Pill, TabPill};
use crate::duo_avatar::{DuoAvatar, DuoAvatarSize};
use crate::persisted::{persisted_bool, persisted_string};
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
/// rules and size caps: every graphic is capped (header/tab icons 28px,
/// email icon 96px), the header, connected line and body sit at
/// `z-index: 1` above it, so content renders above the graphics on
/// all five tabs. The identity header is the two-orchestrator avatar
/// pair (`DuoAvatar`, Large, 110px discs); its own styles ride with
/// the component, not with these rules.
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
            .mews-status-header,.mews-status-connected,.mews-status-body{position:relative;z-index:1}
            .mews-pill{display:inline-flex;align-items:center;justify-content:center;gap:8px;background:#1c1c1e;color:#fff;border-radius:999px;padding:12px 20px;font-weight:600}
            .mews-pill svg{width:20px;height:20px}
            .mews-toggle{width:63px;height:28px;border-radius:999px;background:#636366;position:relative;flex:none;transition:background .15s}
            .mews-toggle.on{background:#0064d4}
            .mews-toggle-knob{position:absolute;top:2px;left:2px;width:24px;height:24px;border-radius:50%;background:#fff;transition:left .15s;box-shadow:0 2px 6px rgba(0,0,0,.4)}
            .mews-toggle.on .mews-toggle-knob{left:37px}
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
            .mews-identity-toggle{flex:none;width:56px;height:56px;border-radius:50%;background:#2c2c2e;position:relative;cursor:pointer;border:none;padding:0}
            .mews-identity-toggle.off::after{opacity:.2}
            .mews-identity-state{font-size:15px;color:#8e8e93;margin-top:8px}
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
            .mews-field{width:100%;box-sizing:border-box;background:#2c2c2e;color:#fff;border:1px solid #3a3a3c;border-radius:12px;padding:12px 14px;font-size:17px;margin-top:10px}
            .mews-field::placeholder{color:#8e8e93}
            .mews-status-dialog-overlay{position:fixed;inset:0;background:rgba(0,0,0,.6);display:flex;align-items:flex-end;justify-content:center;z-index:50}
            .mews-status-dialog-card{width:100%;max-width:480px;background:#1c1c1e;border-radius:24px 24px 0 0;padding:20px 20px 32px}
            .mews-status-dialog-card h2{font-size:22px;font-weight:700;margin:0 0 8px}
            .mews-dialog-buttons{display:flex;gap:12px;margin-top:20px}
            .mews-dialog-buttons .mews-pill{flex:1}
            "
        </style>
    }
}

/// The status screen. `on_close` and `on_share` are the X and share
/// button actions. `on_share` defaults to a no-op when the app does not
/// pass it (fix pass 13, #20: the header Share button calls it, and
/// the app still needs to wire it to a real share sheet — backend/UI
/// work outside this crate).
/// The identity header is the two-orchestrator avatar
/// pair (`DuoAvatar`, Large, NEMOUNON first, UNINIX second, NEMOUNON
/// default active); the orchestrator art is fixed, not user-editable,
/// so there is no edit badge and no avatar prop.
#[component]
pub fn StatusScreen(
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
                <DuoAvatar size=DuoAvatarSize::Large />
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
/// Fix pass 13, #47: the heading count is derived from the rows
/// actually rendered, never a literal. #56: zero rows render the
/// shared empty state instead of a blank list.
#[component]
fn ActivityTab() -> impl IntoView {
    let expanded = RwSignal::new(true);
    let count = SAMPLE_ACTIVITY.len();
    let heading = if count == 1 {
        "1 scheduled task".to_string()
    } else {
        format!("{count} scheduled tasks")
    };
    view! {
        <section aria-label="Activity">
            <button
                type="button"
                class="mews-status-section-head"
                on:click=move |_| expanded.set(!expanded.get())
            >
                <span>{heading}</span>
                <span class="mews-status-chevron">{move || if expanded.get() { "\u{2303}" } else { "\u{2304}" }}</span>
            </button>
            <h2 class="mews-status-section-title">"Today"</h2>
            {if SAMPLE_ACTIVITY.is_empty() {
                view! { <p class="mews-empty-state">"No scheduled tasks yet"</p> }.into_any()
            } else {
                view! {
                    <div class="mews-status-list">
                        {SAMPLE_ACTIVITY.iter().map(|item| {
                            view! {
                                <ListRow
                                    title=item.title
                                    subtitle=item.subtitle
                                    meta=item.time
                                    icon="activity".to_string()
                                />
                            }
                        }).collect::<Vec<_>>()}
                    </div>
                }.into_any()
            }}
        </section>
    }
}

/// Approvals tab (c41): history of past decisions, outcome and age.
/// Reads the rows live from the signal, newest first, so a decision
/// made in chat shows up here without a reload.
/// Fix pass 13, #56: zero rows render the shared empty state.
/// #50: icons are SVG line-icon keys now ("space"/"browser"), not
/// the letter "S" / globe emoji.
#[component]
fn ApprovalsTab(approvals: RwSignal<Vec<ApprovalItem>>) -> impl IntoView {
    view! {
        <section aria-label="Approvals history">
            <h2 class="mews-status-section-title">"Approvals history"</h2>
            {move || {
                let rows = approvals.get();
                if rows.is_empty() {
                    view! { <p class="mews-empty-state">"No approvals yet"</p> }.into_any()
                } else {
                    view! {
                        <div class="mews-status-list">
                            {rows.into_iter().map(|item| {
                                let icon = match item.icon {
                                    ApprovalIcon::Space => "space".to_string(),
                                    ApprovalIcon::Browser => "browser".to_string(),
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
                    }.into_any()
                }
            }}
        </section>
    }
}

/// Browser tasks tab (c42): task count, plus button, task rows.
/// Fix pass 13, #47: the heading count is derived from the rows
/// rendered. #56: zero rows render the shared empty state. The "+"
/// button appends a local task row (frame-only: running a task needs
/// the backend).
#[component]
fn BrowserTasksTab() -> impl IntoView {
    let tasks = RwSignal::new(SAMPLE_BROWSER_TASKS.to_vec());
    view! {
        <section aria-label="Browser tasks">
            <div class="mews-status-section-head">
                <span>{move || {
                    let n = tasks.get().len();
                    if n == 1 { "1 browser task".to_string() } else { format!("{n} browser tasks") }
                }}</span>
                <button
                    type="button"
                    class="mews-status-add-button"
                    aria-label="New browser task"
                    on:click=move |_| {
                        tasks.update(|t| t.push(BrowserTaskItem {
                            title: "New browser task",
                            domain: "Added locally — running a task needs the backend",
                        }));
                    }
                >"+"</button>
            </div>
            {move || {
                let rows = tasks.get();
                if rows.is_empty() {
                    view! { <p class="mews-empty-state">"No browser tasks yet"</p> }.into_any()
                } else {
                    view! {
                        <div class="mews-status-list">
                            {rows.into_iter().map(|item| {
                                view! {
                                    <ListRow
                                        title=item.title
                                        subtitle=item.domain
                                        icon="browser".to_string()
                                    />
                                }
                            }).collect::<Vec<_>>()}
                        </div>
                    }.into_any()
                }
            }}
        </section>
    }
}

/// Identity tab (c43): name, vibe, Edit pill, SOUL and MEMORY cards.
/// Fix pass 13, #20: Edit opens an inline edit mode for the status
/// text (name + vibe) with Save/Cancel — local only, persisted via the
/// shared store so a reload keeps the edit; the backend profile update
/// is a later phase. The toggle circle is a real toggle now: a
/// persisted local signal (identity shown/hidden in this frame).
#[component]
fn IdentityTab() -> impl IntoView {
    let name = persisted_string("status.identity-name", "Cobalt");
    let vibe = persisted_string("status.identity-vibe", "truthful, blunt, friendly.");
    let shown = persisted_bool("toggle.status-identity", true);
    let editing = RwSignal::new(false);
    let draft_name = RwSignal::new(String::new());
    let draft_vibe = RwSignal::new(String::new());
    view! {
        <section aria-label="Identity">
            <div class="mews-identity-head">
                <div>
                    <h2 class="mews-identity-name">{move || name.get()}</h2>
                    <p class="mews-identity-vibe">{move || vibe.get()}</p>
                    <p class="mews-identity-label">"VIBE"</p>
                    <p class="mews-identity-vibe">{move || vibe.get()}</p>
                    <p class="mews-identity-state">
                        {move || if shown.get() { "Identity visible" } else { "Identity hidden" }}
                    </p>
                </div>
                <button
                    type="button"
                    class="mews-identity-toggle"
                    class:off=move || !shown.get()
                    aria-label="Toggle identity visibility"
                    aria-pressed=move || shown.get().to_string()
                    on:click=move |_| shown.set(!shown.get())
                ></button>
            </div>
            {move || if editing.get() {
                view! {
                    <div>
                        <input
                            type="text"
                            class="mews-field"
                            aria-label="Agent name"
                            prop:value=move || draft_name.get()
                            on:input=move |ev| draft_name.set(event_target_value(&ev))
                        />
                        <input
                            type="text"
                            class="mews-field"
                            aria-label="Vibe"
                            prop:value=move || draft_vibe.get()
                            on:input=move |ev| draft_vibe.set(event_target_value(&ev))
                        />
                        <div class="mews-dialog-buttons">
                            <Pill
                                class="mews-email-create"
                                on_click=Callback::new(move |_| {
                                    name.set(draft_name.get());
                                    vibe.set(draft_vibe.get());
                                    editing.set(false);
                                })
                            >"Save"</Pill>
                            <Pill
                                on_click=Callback::new(move |_| editing.set(false))
                            >"Cancel"</Pill>
                        </div>
                        <p class="mews-identity-state">"Saved locally in this frame. Updating the agent profile server-side needs the backend."</p>
                    </div>
                }.into_any()
            } else {
                view! {
                    <Pill
                        class="mews-identity-edit"
                        on_click=Callback::new(move |_| {
                            draft_name.set(name.get());
                            draft_vibe.set(vibe.get());
                            editing.set(true);
                        })
                    >
                        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 20l4.5-1L20 7.5a2.1 2.1 0 0 0-3-3L5.5 16 4 20z" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg>
                        "Edit"
                    </Pill>
                }.into_any()
            }}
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
/// Fix pass 13, #20: "Create an email" opens a dialog with To /
/// Subject / Body. Saving stores a local draft (persisted via the
/// shared store); actually sending the email needs the backend, so
/// the dialog says so and there is no fake "sent" state.
#[component]
fn EmailTab() -> impl IntoView {
    let show_dialog = RwSignal::new(false);
    let saved = RwSignal::new(false);
    let draft_to = persisted_string("status.email-draft-to", "");
    let draft_subject = persisted_string("status.email-draft-subject", "");
    let draft_body = persisted_string("status.email-draft-body", "");
    let to = RwSignal::new(String::new());
    let subject = RwSignal::new(String::new());
    let body = RwSignal::new(String::new());
    view! {
        <section class="mews-email" aria-label="Email">
            <span class="mews-email-icon" aria-hidden="true">
                <svg viewBox="0 0 64 64"><rect x="8" y="18" width="48" height="32" rx="6" fill="#f5d9a8"/><path d="M8 22l24 16 24-16" fill="none" stroke="#a67c52" stroke-width="3" stroke-linejoin="round"/><circle cx="48" cy="14" r="8" fill="#c96f5a"/><path d="M48 9v5M45.5 12h5" stroke="#fff" stroke-width="2" stroke-linecap="round"/></svg>
            </span>
            <h2 class="mews-email-title">"Give Cobalt an email address"</h2>
            <p class="mews-email-body">"Cobalt doesn't have an email address yet"</p>
            <Pill
                class="mews-email-create"
                on_click=Callback::new(move |_| {
                    to.set(draft_to.get());
                    subject.set(draft_subject.get());
                    body.set(draft_body.get());
                    saved.set(false);
                    show_dialog.set(true);
                })
            >"Create an email"</Pill>
            {move || saved.get().then(|| view! {
                <p class="mews-identity-state">
                    "Draft saved locally"
                    {move || if draft_subject.get().is_empty() { String::new() } else { format!(": {}", draft_subject.get()) }}
                    ". Sending needs the backend."
                </p>
            })}
            {move || show_dialog.get().then(|| view! {
                <div
                    class="mews-status-dialog-overlay"
                    on:click=move |_| show_dialog.set(false)
                >
                    <div
                        class="mews-status-dialog-card"
                        role="dialog"
                        aria-label="Create an email"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <h2>"Create an email"</h2>
                        <p class="mews-identity-state">"Saved as a local draft. Sending needs the backend."</p>
                        <input
                            type="email"
                            class="mews-field"
                            placeholder="To"
                            aria-label="To"
                            prop:value=move || to.get()
                            on:input=move |ev| to.set(event_target_value(&ev))
                        />
                        <input
                            type="text"
                            class="mews-field"
                            placeholder="Subject"
                            aria-label="Subject"
                            prop:value=move || subject.get()
                            on:input=move |ev| subject.set(event_target_value(&ev))
                        />
                        <textarea
                            class="mews-field"
                            placeholder="Body"
                            aria-label="Body"
                            rows=5
                            prop:value=move || body.get()
                            on:input=move |ev| body.set(event_target_value(&ev))
                        ></textarea>
                        <div class="mews-dialog-buttons">
                            <Pill
                                class="mews-email-create"
                                on_click=Callback::new(move |_| {
                                    draft_to.set(to.get());
                                    draft_subject.set(subject.get());
                                    draft_body.set(body.get());
                                    saved.set(true);
                                    show_dialog.set(false);
                                })
                            >"Save draft"</Pill>
                            <Pill
                                on_click=Callback::new(move |_| show_dialog.set(false))
                            >"Cancel"</Pill>
                        </div>
                    </div>
                </div>
            })}
        </section>
    }
}
