//! Mews2 approval card, cloned from Muse iOS capture c47.
//!
//! Source of truth: `~/workspace/mews2/MASTER.xml`, section `ui_capture`,
//! item "Approval card", and `~/workspace/mews2/ui-captures/2026-12-05-ios-approval-card-share-space.jpg`
//! (live capture Dec 5, 2026, Muse v18.3.0, iPhone 17 Pro, dark mode).
//!
//! What c47 shows, in order:
//! - A blue "Needs approval" link under the Cobalt avatar/name in the chat
//!   header, while a request is pending.
//! - The card itself, a dark card sitting in the chat flow: a share icon
//!   top left, a heading asking to allow the action, a body warning that
//!   the space may include personal information, information from chats,
//!   and photos or videos shared, a grey detail box with Space and
//!   Visibility rows, then a full-width blue pill "Allow" and below it a
//!   dark grey pill "Deny".
//! - The approval is the explicit-permission gate: nothing consequential
//!   happens until the user says yes. A decision is recorded with its
//!   outcome (see capture c41, approvals history) and is final for that
//!   request. Fix pass 9 (Freddy's word, Dec 6, 2026): after a decision
//!   the card does not sit there showing the outcome, it animates out
//!   (fade plus a slight slide and collapse, ~250ms) and is removed from
//!   the chat view; the decision is recorded in approvals history first,
//!   by the caller, through `on_decide`.

pub mod share;

use leptos::prelude::*;

/// The outcome of an approval request. Pending is the only state in which
/// the card asks anything; Allowed and Denied are terminal, and are
/// recorded in approvals history with outcome and age (c41).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ApprovalDecision {
    Pending,
    Allowed,
    Denied,
}

impl ApprovalDecision {
    /// Short label used when the decided card reports its outcome.
    pub fn outcome_label(&self) -> &'static str {
        match self {
            ApprovalDecision::Pending => "Needs approval",
            ApprovalDecision::Allowed => "Allowed",
            ApprovalDecision::Denied => "Denied",
        }
    }
}

/// One row of the grey detail box on the card: a grey label on the left,
/// the value on the right. c47 rows: Space, Visibility.
#[derive(Clone, PartialEq, Debug)]
pub struct ApprovalDetail {
    pub label: String,
    pub value: String,
}

impl ApprovalDetail {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

/// Everything the card needs to ask. The card never invents wording: the
/// heading, body, and detail rows come from the request, so the user always
/// sees exactly what they are authorizing.
#[derive(Clone, PartialEq, Debug)]
pub struct ApprovalRequest {
    /// Heading, e.g. `Allow Cobalt to share the space "Two Story House Framing Model"?`
    pub heading: String,
    /// Warning body, e.g. the personal-information warning from c47.
    pub body: String,
    /// Rows of the grey detail box.
    pub details: Vec<ApprovalDetail>,
    /// Allow button label. Defaults to "Allow" when empty.
    pub allow_label: String,
    /// Deny button label. Defaults to "Deny" when empty.
    pub deny_label: String,
}

impl ApprovalRequest {
    pub fn new(heading: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            heading: heading.into(),
            body: body.into(),
            details: Vec::new(),
            allow_label: "Allow".to_string(),
            deny_label: "Deny".to_string(),
        }
    }

    pub fn with_details(mut self, details: Vec<ApprovalDetail>) -> Self {
        self.details = details;
        self
    }
}

/// The share icon at the top left of the card in c47: a cube with a curved
/// arrow around it. Inline SVG, currentColor, no emoji.
#[component]
pub fn ShareIcon() -> impl IntoView {
    view! {
        <svg
            class="approval-icon"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
        >
            <path d="M12 2.5 20 6.5v9l-8 4-8-4v-9l8-4Z" />
            <path d="M12 11.5 20 6.5" />
            <path d="M12 11.5v8" />
            <path d="M4 6.5 12 11.5" />
            <path d="M17.5 14.5a4.5 4.5 0 1 1-1.2-5.6" />
            <path d="M17.8 6.6v2.6h-2.6" />
        </svg>
    }
}

/// The blue "Needs approval" link that sits under the agent avatar and
/// name in the chat header while a request is pending (c47). Tapping it
/// focuses the pending card. Hidden once every request is decided.
#[component]
pub fn NeedsApprovalLink(
    /// Number of pending requests. Shown only when greater than 1.
    #[prop(default = 1)]
    pending_count: usize,
    /// What happens when the user taps the link (scroll to / focus the card).
    #[prop(default = Callback::new(|_| ()))]
    on_click: Callback<()>,
) -> impl IntoView {
    let label = if pending_count > 1 {
        format!("Needs approval ({pending_count})")
    } else {
        "Needs approval".to_string()
    };
    view! {
        <button
            type="button"
            class="needs-approval-link"
            on:click=move |_| on_click.run(())
        >
            {label}
        </button>
    }
}

/// The approval card itself, cloned from c47.
///
/// Layout, top to bottom: heading row (share icon left, heading right),
/// warning body, grey detail box, full-width blue Allow pill, dark grey
/// Deny pill below it. After a decision the buttons disable, the card
/// shows the outcome briefly, and it animates out: the section gains the
/// `approval-leaving` class, which fades it, slides it up a little, and
/// collapses it over ~250ms, and the caller then removes it from the
/// view. A decided request is history, not a question, so it does not
/// stay in the chat.
#[component]
pub fn ApprovalCard(
    request: ApprovalRequest,
    /// Fired exactly once, with the user's decision, when they tap Allow
    /// or Deny. The caller records it (approvals history, c41) and then
    /// performs or abandons the gated action.
    #[prop(default = Callback::new(|_| ()))]
    on_decide: Callback<ApprovalDecision>,
) -> impl IntoView {
    let decision = RwSignal::new(ApprovalDecision::Pending);
    let request_for_allow = request.clone();
    let request_for_deny = request.clone();

    let allow = move |_| {
        if decision.get() == ApprovalDecision::Pending {
            decision.set(ApprovalDecision::Allowed);
            on_decide.run(ApprovalDecision::Allowed);
        }
    };
    let deny = move |_| {
        if decision.get() == ApprovalDecision::Pending {
            decision.set(ApprovalDecision::Denied);
            on_decide.run(ApprovalDecision::Denied);
        }
    };

    view! {
        <section
            class="approval-card"
            class:approval-decided=move || decision.get() != ApprovalDecision::Pending
            class:approval-leaving=move || decision.get() != ApprovalDecision::Pending
            role="group"
            aria-label="Approval request"
        >
            <header class="approval-heading-row">
                <ShareIcon />
                <h2 class="approval-heading">{request_for_allow.heading.clone()}</h2>
            </header>
            <p class="approval-body">{request_for_allow.body.clone()}</p>
            {if !request_for_deny.details.is_empty() {
                view! {
                    <dl class="approval-details">
                        {request_for_deny
                            .details
                            .into_iter()
                            .map(|detail| {
                                view! {
                                    <div class="approval-detail-row">
                                        <dt class="approval-detail-label">{detail.label}</dt>
                                        <dd class="approval-detail-value">{detail.value}</dd>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </dl>
                }
                    .into_any()
            } else {
                view! { <></> }.into_any()
            }}
            <div class="approval-actions">
                <button
                    type="button"
                    class="approval-allow"
                    disabled=move || decision.get() != ApprovalDecision::Pending
                    on:click=allow
                >
                    {request.allow_label.clone()}
                </button>
                <button
                    type="button"
                    class="approval-deny"
                    disabled=move || decision.get() != ApprovalDecision::Pending
                    on:click=deny
                >
                    {request.deny_label.clone()}
                </button>
            </div>
            <p class="approval-outcome">
                {move || {
                    match decision.get() {
                        ApprovalDecision::Pending => "".to_string(),
                        ApprovalDecision::Allowed => "Allowed".to_string(),
                        ApprovalDecision::Denied => "Denied".to_string(),
                    }
                }}
            </p>
        </section>
    }
}
