//! Mews2 Settings batch three: captures c23-c28.
//!
//! Self-contained Leptos CSR components (the shared component set from
//! the S5 UI core agent may not exist yet, so the small pill, toggle,
//! and row primitives live in `components` here).
//!
//! Screens, each matching its capture:
//! - `secure_credentials_store` (c23): domain plus masked username rows.
//! - `wallet_screen` (c24): Link and Shop Pay, both Add, no PayPal.
//! - `devices_screen` (c25): iPhone 17 Pro Active, Allow community
//!   devices toggle OFF.
//! - `settings_top_dark` (c26): Free plan card, usage bars, rows.
//! - `upgrade_screen` (c27, rebuilt on the flat d20 plans Dec 6, 2026):
//!   Your key / Request usage cards, the four flat plans, "Upgrade to
//!   Plus" and "Add your own NVIDIA key". No "Buy more tokens".
//! - `connectors_screen` (c28): search, Available/Connected tabs,
//!   Featured, and the full verified category lists.
//!
//! Data is static and matches the captures exactly, including the
//! masked usernames as the app itself shows them. No live data, no
//! accounts, no secrets.

pub mod components;
pub mod connectors;
pub mod credentials;
pub mod devices;
pub mod settings_top;
pub mod upgrade;
pub mod wallet;

pub use connectors::ConnectorsScreen as connectors_screen;
pub use credentials::SecureCredentialsStore as secure_credentials_store;
pub use devices::DevicesScreen as devices_screen;
pub use settings_top::SettingsTopDark as settings_top_dark;
pub use upgrade::UpgradeScreen as upgrade_screen;
pub use wallet::WalletScreen as wallet_screen;

/// All six screens of this batch, in capture order, as a convenience
/// for the app shell that mounts them.
pub fn settings_c_screen_names() -> [&'static str; 6] {
    [
        "Secure credentials store",
        "Wallet",
        "Devices",
        "Settings",
        "Upgrade for more Mews2",
        "Connectors",
    ]
}
