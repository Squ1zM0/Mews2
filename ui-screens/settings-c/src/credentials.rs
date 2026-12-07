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
/// NOTE (fix pass 8, item 10): the capture shows api.github.com five
/// times as visually identical rows (no username line on any of them),
/// but the sample keeps one row per domain — duplicate rows are a
/// sample-data defect, not five distinguishable credentials.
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
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    // Fix pass 13, #19: Back goes to the settings-c root ("settings-top")
    // when the app passes `on_navigate`, else falls back to `on_close`.
    // (Leptos optional props take the inner type, not Option, so the
    // choice is made here and handed to ScreenHeader as one callback.)
    let back = match on_navigate {
        Some(cb) => Callback::new(move |_| cb.run("settings-top")),
        None => close,
    };
    // Fix pass 13, #44: rows open a local detail panel (the username
    // stays masked — it is never unmasked in this frame), and "+" opens
    // a local add-credential panel. Saving a credential for real needs
    // the backend credentials store, so the panel says so and stores
    // nothing locally. No capture shows either destination.
    let (selected, set_selected) = signal(None::<usize>);
    let (show_add, set_show_add) = signal(false);
    let open_add = Callback::new(move |_| set_show_add.set(true));
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <ScreenHeader
                title="Secure credentials store"
                plus=true
                on_back=back
                on_plus=open_add
            />
            {move || match selected.get() {
                Some(i) => {
                    let cred = &CREDENTIALS[i];
                    view! {
                        <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; padding:20px;">
                            <div style="font-size:22px; font-weight:700; color:#ffffff;">{cred.domain}</div>
                            <div style="font-size:16px; color:#8e8e93; margin-top:8px;">
                                {match cred.masked_username {
                                    Some(u) => format!("Username: {u} (masked — never unmasked here)"),
                                    None => "No username shown for this credential.".to_string(),
                                }}
                            </div>
                            <p style="font-size:16px; line-height:1.45; color:#8e8e93;">
                                "Editing or deleting a credential needs the backend credentials store."
                            </p>
                            <button
                                style="background:transparent; border:none; padding:0; font-size:17px; color:#0a84ff; cursor:pointer;"
                                on:click=move |_| set_selected.set(None)
                            >
                                "Back to credentials"
                            </button>
                        </div>
                    }.into_any()
                }
                None => view! {
                    <div>
                        {CREDENTIALS
                            .iter()
                            .enumerate()
                            .map(|(i, c)| {
                                view! {
                                    <Row
                                        label=c.domain
                                        sub=c.masked_username
                                        chevron=true
                                        on_click=Callback::new(move |_| set_selected.set(Some(i)))
                                    />
                                }
                            })
                            .collect_view()}
                    </div>
                }.into_any(),
            }}
            {move || show_add.get().then(|| view! {
                <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; padding:20px;">
                    <div style="font-size:22px; font-weight:700; color:#ffffff;">"Add a credential"</div>
                    <p style="font-size:16px; line-height:1.45; color:#8e8e93;">
                        "Adding a credential saves it to the secure store, which needs the backend. Nothing is stored locally by this panel."
                    </p>
                    <button
                        style="background:transparent; border:none; padding:0; font-size:17px; color:#0a84ff; cursor:pointer;"
                        on:click=move |_| set_show_add.set(false)
                    >
                        "Close"
                    </button>
                </div>
            })}
        </div>
    }
}
