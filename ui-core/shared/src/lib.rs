//! Mews2 shared UI components and the status screen.
//!
//! Source of truth: MASTER.xml `ui_capture` (status screen item) and the
//! live iOS captures c40-c44 in `workspace/mews2/ui-captures/`:
//!   c40 status activity, c41 status approvals history,
//!   c42 status browser tasks, c43 status identity, c44 status email.
//! Dark theme, near-black background, as captured on Muse v18.3.0.

pub mod components;
pub mod duo_avatar;
pub mod persisted;
pub mod status;
pub mod theme;

pub use components::{Card, ListRow, Pill, TabPill, Toggle, ToggleStyles};
pub use persisted::{
    clear_mews2_local_state, copy_to_clipboard, download_text_file,
    file_input_first_name, load_bool, load_string, local_export_json,
    persisted_bool, persisted_string, reload_page, remove_key, save_bool,
    save_string,
};
pub use duo_avatar::{DuoAvatar, DuoAvatarSize, DuoAvatarStyles, Orchestrator};
pub use status::{
    ApprovalIcon, ApprovalItem, StatusScreen, StatusStyles, StatusTab, SAMPLE_APPROVALS,
};
