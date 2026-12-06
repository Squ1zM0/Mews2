//! Binary entry for the Trunk build: mounts the Feed screen.
//!
//! The library crate carries the components; this binary is only the mount
//! point Trunk needs. Swap `FeedScreen` for the app shell once the S5 UI
//! core agent's shell lands.

use leptos::prelude::*;
use mews2_feed_panel::FeedScreen;

fn main() {
    mount_to_body(|| view! { <FeedScreen /> });
}
