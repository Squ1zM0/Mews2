//! Wallet, capture c24 (dark mode).
//! Back arrow top left. Centred wallet icon in a dark rounded square,
//! title Wallet, subtext about saving payment methods for Cobalt.
//! One dark card with two rows: Link (green icon) and Shop Pay
//! (purple icon), each with Add in blue at right. Both show Add, so
//! neither is connected. There is NO PayPal row: wallet is Link plus
//! Shop Pay only for this account (Dec 4 probe p8).

use leptos::prelude::*;

/// One wallet provider row.
pub struct WalletProvider {
    /// Short mark shown in the coloured icon square.
    pub mark: &'static str,
    /// Icon background colour.
    pub colour: &'static str,
    pub name: &'static str,
    /// True when a payment method is saved for this provider.
    pub connected: bool,
}

/// Exactly the providers on c24. PayPal is deliberately absent.
pub const PROVIDERS: &[WalletProvider] = &[
    WalletProvider {
        mark: "›",
        colour: "#00d26a",
        name: "Link",
        connected: false,
    },
    WalletProvider {
        mark: "shop",
        colour: "#5e2bff",
        name: "Shop Pay",
        connected: false,
    },
];

#[component]
pub fn wallet_screen() -> impl IntoView {
    view! {
        <div style="background:#000000; min-height:100vh; font-family:-apple-system, sans-serif;">
            <div style="padding:12px 16px;">
                <span style="width:44px; height:44px; border-radius:50%; background:#2c2c2e; display:flex; align-items:center; justify-content:center; font-size:26px; color:#ffffff;">"‹"</span>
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
                                <span style=format!("width:48px; height:48px; border-radius:14px; background:{}; color:#ffffff; display:flex; align-items:center; justify-content:center; font-size:20px; font-weight:700; margin-right:14px;", p.colour)>
                                    {p.mark}
                                </span>
                                <span style="flex:1; font-size:20px; color:#ffffff;">{p.name}</span>
                                <span style="font-size:19px; color:#0a84ff; font-weight:600;">
                                    {if p.connected { "View" } else { "Add" }}
                                </span>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
