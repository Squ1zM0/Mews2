//! Demo host for the approval card: mounts the c47 share-space card with
//! the "Needs approval" header link above it, the way it sits in chat.
//! This binary exists so the card can be previewed with `trunk serve`;
//! the library crate is the deliverable.

use leptos::prelude::*;
use mews2_approval_card::share::two_story_house_share_request;
use mews2_approval_card::{ApprovalCard, ApprovalDecision, NeedsApprovalLink};

#[component]
fn ApprovalDemo() -> impl IntoView {
    let decision = RwSignal::new(ApprovalDecision::Pending);
    let on_decide = Callback::new(move |d: ApprovalDecision| {
        decision.set(d);
    });

    view! {
        <main class="approval-demo">
            <header class="approval-demo-header">
                <div class="approval-demo-avatar" aria-hidden="true">
                    "C"
                </div>
                <p class="approval-demo-name">"Cobalt"</p>
                <Show when=move || decision.get() == ApprovalDecision::Pending>
                    <NeedsApprovalLink on_click=Callback::new(|_| ()) />
                </Show>
            </header>
            <ApprovalCard
                request=two_story_house_share_request()
                on_decide=on_decide
            />
            <p class="approval-demo-record">
                {move || {
                    match decision.get() {
                        ApprovalDecision::Pending => "No decision yet. Nothing has been shared.".to_string(),
                        ApprovalDecision::Allowed => "Recorded: Allowed. The share may now proceed.".to_string(),
                        ApprovalDecision::Denied => "Recorded: Denied. Nothing was shared.".to_string(),
                    }
                }}
            </p>
        </main>
    }
}

fn main() {
    leptos::mount::mount_to_body(ApprovalDemo);
}
