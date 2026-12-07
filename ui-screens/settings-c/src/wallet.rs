//! Wallet, capture c24 (dark mode).
//! Back arrow top left. Centred wallet icon in a dark rounded square,
//! title Wallet, subtext about saving payment methods for Cobalt.
//! One dark card with two rows: Link (green icon) and Shop Pay
//! (purple icon), each with Add in blue at right. Both show Add, so
//! neither is connected. There is NO PayPal row: wallet is Link plus
//! Shop Pay only for this account (Dec 4 probe p8).
//!
//! Fix pass 13, #19: Back returns to the settings-c root (key
//! "settings-top") via `on_navigate` when provided, else falls back
//! to `on_close` instead of a no-op. Add opens a local dialog: adding
//! a payment method needs the wallet backend, and the dialog says so.

use leptos::prelude::*;

/// One wallet provider row.
pub struct WalletProvider {
    /// Mark shown in the coloured icon square: the Link mark is a real
    /// link icon (F13), anything else is short text kept small with
    /// padding inside the tile so it never fills it edge-to-edge.
    pub mark: WalletMark,
    /// Icon background colour.
    pub colour: &'static str,
    pub name: &'static str,
    /// True when a payment method is saved for this provider.
    pub connected: bool,
}

/// The mark inside a wallet provider's icon tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalletMark {
    /// A link icon, drawn as SVG.
    Link,
    /// Short text, rendered small with padding.
    Text(&'static str),
}

/// Exactly the providers on c24. PayPal is deliberately absent.
pub const PROVIDERS: &[WalletProvider] = &[
    WalletProvider {
        mark: WalletMark::Link,
        colour: "#00d26a",
        name: "Link",
        connected: false,
    },
    WalletProvider {
        mark: WalletMark::Text("shop"),
        colour: "#5e2bff",
        name: "Shop Pay",
        connected: false,
    },
];

#[component]
pub fn wallet_screen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let nav = on_navigate;
    let (add_open, set_add_open) = signal(None::<&'static str>);
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <div style="padding:12px 16px;">
                <button
                    style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; border:none; display:flex; align-items:center; justify-content:center; font-size:26px; color:#ffffff; cursor:pointer;"
                    aria-label="Back"
                    on:click=move |_| {
                        if let Some(cb) = nav {
                            cb.run("settings-top");
                        } else {
                            close.run(());
                        }
                    }
                >
                    "‹"
                </button>
            </div>
            <div style="text-align:center; padding:48px 32px 8px 32px;">
                <div style="width:96px; height:96px; border-radius:24px; background:#2c2c2e; margin:0 auto; display:flex; align-items:center; justify-content:center; font-size:44px; color:#ffffff;">
                    "▤"
                </div>
                <h1 style="margin:24px 0 0 0; font-size:30px; font-weight:700; color:#ffffff;">"Wallet"</h1>
                <p style="margin:12px 0 0 0; font-size:17px; line-height:1.45; color:#8e8e93;">
                    "Securely save payment methods for Cobalt to use when making purchases for you."
                </p>
            </div>
            <div style="background:#2c2c2e; border-radius:24px; margin:28px 16px;">
                {PROVIDERS
                    .iter()
                    .map(|p| {
                        view! {
                            <div style="display:flex; align-items:center; padding:16px 20px; border-bottom:1px solid #38383a;">
                                <span style=format!("width:48px; height:48px; border-radius:14px; background:{}; color:#ffffff; display:flex; align-items:center; justify-content:center; margin-right:14px; padding:0 6px; box-sizing:border-box; flex-shrink:0;", p.colour)>
                                    {match p.mark {
                                        WalletMark::Link => view! {
                                            <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                                <path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" />
                                                <path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" />
                                            </svg>
                                        }
                                        .into_any(),
                                        WalletMark::Text(text) => view! {
                                            <span style="font-size:15px; font-weight:700; line-height:1;">{text}</span>
                                        }
                                        .into_any(),
                                    }}
                                </span>
                                <span style="flex:1; font-size:20px; color:#ffffff;">{p.name}</span>
                                <button
                                    style="background:transparent; border:none; padding:0; font-size:19px; color:#0a84ff; font-weight:600; cursor:pointer;"
                                    on:click=move |_| set_add_open.set(Some(p.name))
                                >
                                    {if p.connected { "View" } else { "Add" }}
                                </button>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
            {move || add_open.get().map(|name| view! {
                <div style="background:#2c2c2e; border-radius:24px; margin:12px 16px; padding:20px;">
                    <div style="font-size:22px; font-weight:700; color:#ffffff;">{format!("Add {name}")}</div>
                    <p style="font-size:16px; line-height:1.45; color:#8e8e93;">
                        "Adding a payment method needs the wallet backend. Nothing is added by this panel."
                    </p>
                    <button
                        style="background:transparent; border:none; padding:0; font-size:17px; color:#0a84ff; cursor:pointer;"
                        on:click=move |_| set_add_open.set(None)
                    >
                        "Close"
                    </button>
                </div>
            })}
        </div>
    }
}
