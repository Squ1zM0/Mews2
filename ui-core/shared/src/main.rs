//! Standalone preview binary: mounts the status screen so Trunk can
//! serve it for a side-by-side check against captures c40-c44.

use leptos::mount::mount_to_body;
use leptos::prelude::*;
use mews2_shared::StatusScreen;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <StatusScreen /> });
}
