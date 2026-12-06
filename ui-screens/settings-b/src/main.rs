//! Binary entry point: mounts the Settings batch two root component.

use leptos::prelude::*;
use mews2_settings_b::SettingsB;

fn main() {
    mount_to_body(SettingsB);
}
