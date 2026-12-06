//! Binary entry point: mount the Settings batch-one screens.

use leptos::prelude::*;
use mews2_settings_a::SettingsBatchOne;

fn main() {
    mount_to_body(|| {
        view! { <SettingsBatchOne /> }
    });
}
