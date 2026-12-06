//! Mews2 Account screen: the user's Supabase Auth account.
//! Reached from the "Mews2 Account" row on the Settings Main list
//! (navigation key "account", F33). Shows the account fields the app
//! can actually show and a sign-out action. Sample values only; no
//! live Supabase call is wired in this build.

use crate::components::*;
use leptos::prelude::*;

/// Mews2 Account screen: email, display name, agent name, sign out.
/// The back arrow navigates to Main via `on_navigate("main")` when
/// provided (F32/F33); without it the button is inert, as before.
/// `on_sign_out` runs when Sign out is tapped; without it the button
/// is inert, as before.
#[component]
pub fn Mews2Account(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_sign_out: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let sign_out = on_sign_out.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="screen">
            <BackHeader title="Mews2 Account" on_navigate=nav />
            <SectionLabel text="Your account" />
            <Card>
                <p class="card-body">
                    "Signed in with your Mews2 account."
                </p>
            </Card>
            <Card>
                <p class="card-title">"Email"</p>
                <p class="card-body">"freddy@example.com"</p>
                <p class="card-title">"Display name"</p>
                <p class="card-body">"Freddy"</p>
                <p class="card-title">"Agent name"</p>
                <p class="card-body">"Cobalt"</p>
            </Card>
            <Card>
                <button
                    class="logout-row"
                    on:click=move |_| sign_out.run(())
                >
                    "Sign out"
                </button>
            </Card>
        </div>
    }
}
