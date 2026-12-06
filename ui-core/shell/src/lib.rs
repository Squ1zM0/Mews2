//! Mews2 app shell and bottom navbar.
//!
//! Clone of the Muse iOS chat screen, capture c1 (Dec 5 2026, Muse v18.3.0,
//! iPhone 17 Pro). The bottom navbar is a dark pill bar with five SVG icons
//! and text labels, in this fixed order: Chat, Feed, Ideas, Goals, Library.
//! Chat stays first and cannot be moved or removed. The selected tab gets a
//! lighter dark pill behind its icon.
//!
//! The shell owns the active tab as a signal. Each tab's screen content is
//! supplied by the caller as children; this crate only builds the shell and
//! the navbar, not the screens behind the tabs.

pub mod icons;
pub mod navbar;
pub mod shell;

pub use icons::Tab;
pub use navbar::BottomNavbar;
pub use shell::AppShell;

use leptos::prelude::ClassAttribute;
#[cfg(feature = "standalone-demo")]
use wasm_bindgen::prelude::*;

/// Entry point for the standalone Trunk CSR demo only.
/// Gated behind `standalone-demo`: the assembled app in ui/app owns the
/// single start function, and a second exported `main` breaks wasm-bindgen.
#[cfg(feature = "standalone-demo")]
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(|| {
        leptos::prelude::view! {
            <AppShell>
                <div class="mews2-content-placeholder"></div>
            </AppShell>
        }
    });
}
