//! Mews2 Settings screens, batch one (captures c3-c12).
//! Leptos CSR components, self-contained: the shared UI-core component
//! set may not exist yet, so this crate defines its own small pill,
//! toggle, and row components in `components`.

pub mod archived;
pub mod components;
pub mod help_legal;
pub mod report_data;
pub mod settings_top;

use archived::{ArchivedChats, DownloadDataDialog, ImportMemory};
use help_legal::{HelpSupport, LegalInfo};
use leptos::prelude::*;
use report_data::{DataControls, ReportIssue};
use settings_top::{SettingsBottom, SettingsMid, SettingsTop};

/// All ten screens from batch one, in capture order, for preview.
/// The real app routes to one screen at a time; this root only exists
/// so the batch can be checked visually in one place.
#[component]
pub fn SettingsBatchOne() -> impl IntoView {
    view! {
        <main class="settings-batch">
            <SettingsTop />
            <SettingsMid />
            <SettingsBottom />
            <HelpSupport />
            <LegalInfo />
            <ReportIssue />
            <DataControls />
            <ArchivedChats />
            <ImportMemory />
            <DownloadDataDialog />
        </main>
    }
}
