//! Secure credentials store, capture c23 (dark mode).
//! Back arrow top left, title centred, plus button top right.
//! Plain list: each row is a domain with a masked username below it
//! in grey and a chevron right. Usernames are recorded ONLY in the
//! masked form the app itself shows; they are never unmasked.

use crate::components::{Row, ScreenHeader};
use leptos::prelude::*;

/// One stored credential: domain plus the masked username the app shows.
/// `None` means no username line was visible for that row in the capture.
pub struct Credential {
    pub domain: &'static str,
    pub masked_username: Option<&'static str>,
}

/// Rows visible in c23, in the order shown. The list scrolls on; the
/// capture cuts off at huggingface.co, so this is the visible head.
pub const CREDENTIALS: &[Credential] = &[
    Credential {
        domain: "airforcefilterdemo.vercel.app",
        masked_username: Some("o***rs@a***er.com"),
    },
    Credential {
        domain: "amazon.com",
        masked_username: None,
    },
    Credential {
        domain: "api.github.com",
        masked_username: None,
    },
    Credential {
        domain: "api.github.com",
        masked_username: None,
    },
    Credential {
        domain: "api.github.com",
        masked_username: None,
    },
    Credential {
        domain: "api.github.com",
        masked_username: None,
    },
    Credential {
        domain: "api.github.com",
        masked_username: None,
    },
    Credential {
        domain: "backstage.com",
        masked_username: Some("v***rt@g***.com"),
    },
    Credential {
        domain: "bodalgo.com",
        masked_username: Some("f***ii"),
    },
    Credential {
        domain: "etsy.com",
        masked_username: Some("c***op@g***.com"),
    },
    Credential {
        domain: "google.com",
        masked_username: Some("c***co@g***.com"),
    },
    Credential {
        domain: "huggingface.co",
        masked_username: None,
    },
];

#[component]
pub fn secure_credentials_store(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    // No close control on this screen; the prop is accepted so the
    // screen matches the settings-c interface.
    let _ = on_close;
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <ScreenHeader title="Secure credentials store" plus=true on_navigate=nav />
            <div>
                {CREDENTIALS
                    .iter()
                    .map(|c| {
                        view! { <Row label=c.domain sub=c.masked_username chevron=true /> }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
