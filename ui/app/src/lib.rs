//! Mews2 assembled UI app.
//!
//! The app shell (mews2-shell) is the root: its bottom navbar and layout
//! classes frame every screen. The app owns the active tab signal and
//! switches the content area per tab, because `AppShell` keeps its own tab
//! signal internal and does not expose it, so it cannot drive tab switching
//! for a caller. `AppShell` itself is left untouched as the standalone demo
//! shell; this crate reuses its `BottomNavbar`, `Tab`, and CSS classes.
//! A future small change to shell.rs could expose the signal and let
//! `AppShell` be the root directly; that is follow-up work, not done here,
//! because the integration brief forbids rewriting the original crates.
//!
//! Screens mounted, all from the Dec 5, 2026 micro-builders:
//! - Chat tab: approval card (c47 request, pending) above the chat view;
//!   after Allow or Deny it animates out over ~250ms and leaves, and the
//!   decision is recorded in the live Approvals history (fix pass 9).
//! - Feed tab: FeedScreen. Ideas tab: IdeasTab. Goals tab: GoalsTab.
//!   Library tab: LibraryTab.
//! - Status screen (tap-avatar destination, c40-c44) and Settings (all
//!   three batches) are not bottom tabs in Muse, so this assembly exposes
//!   them through a small scaffolding nav row at the top of the content
//!   area. That row is assembly scaffolding, not part of the Muse UI being
//!   cloned, same precedent as the screen switcher in `SettingsB`. The
//!   real triggers (avatar tap, settings gear tap) need navigation
//!   callbacks the screen crates do not expose yet; wiring them is
//!   follow-up work, not a rewrite of the screen crates.

use std::time::Duration;

use leptos::leptos_dom::helpers::set_timeout_with_handle;
use leptos::prelude::*;
use mews2_approval_card::{
    share::share_space_request, ApprovalCard, ApprovalDecision, NeedsApprovalLink,
};
use mews2_chat_ui::ChatView;
use mews2_feed_panel::FeedScreen;
use mews2_settings_a::{
    account::Mews2Account,
    archived::{ArchivedChats, ImportMemory},
    help_legal::{HelpSupport, LegalInfo},
    report_data::{DataControls, ReportIssue},
    SettingsBatchOne,
};
use mews2_settings_b::{SettingsB, SettingsBScreen};
use mews2_shared::{ApprovalIcon, ApprovalItem, StatusScreen, SAMPLE_APPROVALS};
use mews2_shell::{BottomNavbar, Tab};
use mews2_tabs::{GoalsTab, IdeasTab, LibraryTab};
use settings_c::{
    connectors::ConnectorsScreen, credentials::SecureCredentialsStore,
    devices::DevicesScreen, settings_top::SettingsTopDark, upgrade::UpgradeScreen,
    wallet::WalletScreen,
};
use wasm_bindgen::prelude::*;

/// Entry point for the Trunk CSR build.
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(Mews2App);
}

/// Every screen the assembled app can show.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Chat,
    Feed,
    Ideas,
    Goals,
    Library,
    Status,
    Settings,
}

impl From<Tab> for Screen {
    fn from(tab: Tab) -> Self {
        match tab {
            Tab::Chat => Screen::Chat,
            Tab::Feed => Screen::Feed,
            Tab::Ideas => Screen::Ideas,
            Tab::Goals => Screen::Goals,
            Tab::Library => Screen::Library,
        }
    }
}

impl Screen {
    /// The bottom tab this screen corresponds to, if it is one.
    /// Status and Settings are not tabs, so they return `None` and leave
    /// the navbar's active tab untouched.
    fn tab(self) -> Option<Tab> {
        match self {
            Screen::Chat => Some(Tab::Chat),
            Screen::Feed => Some(Tab::Feed),
            Screen::Ideas => Some(Tab::Ideas),
            Screen::Goals => Some(Tab::Goals),
            Screen::Library => Some(Tab::Library),
            Screen::Status | Screen::Settings => None,
        }
    }
}

/// Which Settings batch the Settings screen shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsSection {
    /// Batch one, captures c3-c12.
    Main,
    /// Batch two, captures c13-c22, with its own screen switcher.
    SubScreens,
    /// Batch three, captures c23-c28.
    WalletMore,
    /// Single settings-a screens, reached from Main rows (F32/F33).
    DataControls,
    Report,
    Help,
    Legal,
    Archived,
    ImportMemory,
    /// Mews2 Account screen, reached from the "Mews2 Account" Main row.
    Account,
}

/// Which batch-three screen the Settings screen shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsCScreen {
    Connectors,
    Credentials,
    Devices,
    SettingsTop,
    Upgrade,
    Wallet,
}

/// F28: reset scroll to the top on tab navigation and screen changes.
/// Both the window scroll and the shell `.mews2-content` scroll position
/// are reset, so a new tab never inherits the previous page's offset.
fn reset_scroll() {
    if let Some(window) = web_sys::window() {
        // No-arg scroll_to() scrolls to the top-left corner.
        window.scroll_to();
        if let Some(document) = window.document() {
            if let Ok(Some(content)) = document.query_selector(".mews2-content") {
                content.set_scroll_top(0);
            }
        }
    }
}

/// Switch to `next`, remembering the current screen as the previous one
/// (F34: Settings Close returns there), and reset scroll to top (F28).
/// Navigating to the screen already shown leaves `prev` untouched.
fn go_to(screen: RwSignal<Screen>, prev: RwSignal<Option<Screen>>, next: Screen) {
    if screen.get() != next {
        prev.set(Some(screen.get()));
    }
    screen.set(next);
    reset_scroll();
}

/// The assembled app: shell layout, bottom navbar, switchable content.
#[component]
pub fn Mews2App() -> impl IntoView {
    let active = RwSignal::new(Tab::Chat);
    let screen = RwSignal::new(Screen::Chat);
    // F34: the screen shown before the current one, so Settings Close can
    // return to the previous tab. Set by `go_to` on every screen change.
    let prev = RwSignal::new(None::<Screen>);
    let settings_section = RwSignal::new(SettingsSection::Main);
    let settings_c_screen = RwSignal::new(SettingsCScreen::Connectors);
    // Which settings-b screen a Main row asked for; SettingsB mounts on it.
    let settings_b_screen = RwSignal::new(SettingsBScreen::Redeem);
    // Fix pass 9 (Dec 6, 2026): the chat approval card's dismiss state.
    // `approvals` is the live Approvals history the Status screen reads:
    // a decision on the card is recorded here first, newest row on top,
    // so the record survives the card leaving. `approval_visible` gates
    // the card and its "Needs approval" link in the chat view.
    let approvals = RwSignal::new(SAMPLE_APPROVALS.to_vec());
    let approval_visible = RwSignal::new(true);
    let on_approval_decide = Callback::new(move |decision: ApprovalDecision| {
        // Record first, before the card leaves. Allow and Deny both get
        // a history row; the outcome wording matches the c41 rows.
        let outcome = match decision {
            ApprovalDecision::Allowed => "Approved sharing",
            ApprovalDecision::Denied => "Declined",
            ApprovalDecision::Pending => return,
        };
        approvals.update(|rows| {
            rows.insert(
                0,
                ApprovalItem {
                    icon: ApprovalIcon::Space,
                    title: "Share \u{201c}Two Story House Framing Model\u{201d}?",
                    body: "This shares the approved version using the access shown below. Later code changes req\u{2026}",
                    outcome,
                    age: "Just now",
                },
            );
        });
        // Then let the card's 250ms leave animation play before removing
        // it from the chat view. If the timer cannot be set, remove it
        // at once rather than leaving a decided card stuck on screen.
        if set_timeout_with_handle(
            move || approval_visible.set(false),
            Duration::from_millis(250),
        )
        .is_err()
        {
            approval_visible.set(false);
        }
    });
    let on_select = Callback::new(move |tab: Tab| {
        active.set(tab);
        go_to(screen, prev, Screen::from(tab));
    });
    // Fix pass 8: the side-panel drawer's destination keys. Tab keys
    // switch the bottom tab like the navbar does; Status and Settings
    // are not tabs, so they land on their screens the same way the
    // assembly scaffolding buttons do (Settings always reopens on Main).
    let navigate_drawer = Callback::new(move |key: &'static str| {
        match key {
            "chat" => {
                active.set(Tab::Chat);
                go_to(screen, prev, Screen::Chat);
            }
            "feed" => {
                active.set(Tab::Feed);
                go_to(screen, prev, Screen::Feed);
            }
            "ideas" => {
                active.set(Tab::Ideas);
                go_to(screen, prev, Screen::Ideas);
            }
            "goals" => {
                active.set(Tab::Goals);
                go_to(screen, prev, Screen::Goals);
            }
            "library" => {
                active.set(Tab::Library);
                go_to(screen, prev, Screen::Library);
            }
            "status" => go_to(screen, prev, Screen::Status),
            "settings" => {
                settings_section.set(SettingsSection::Main);
                settings_c_screen.set(SettingsCScreen::Connectors);
                settings_b_screen.set(SettingsBScreen::Redeem);
                go_to(screen, prev, Screen::Settings);
            }
            _ => {}
        }
    });
    // X on the status screen returns to the chat tab.
    let close_status = Callback::new(move |_| {
        active.set(Tab::Chat);
        go_to(screen, prev, Screen::Chat);
    });
    // F34: Settings Close returns to the previous tab (or Chat if none).
    // Syncs the navbar when the previous screen is a tab; Status/Settings
    // as a previous screen leave the navbar on its last tab.
    let close_settings = Callback::new(move |_| {
        let target = prev.get().unwrap_or(Screen::Chat);
        if let Some(tab) = target.tab() {
            active.set(tab);
        }
        go_to(screen, prev, target);
    });
    // Navigation contract shared with the settings screens: a screen key
    // from a settings row selects the matching batch/section, and always
    // lands on the Settings screen. Unknown keys land on Main.
    let navigate_settings = Callback::new(move |key: &'static str| {
        match key {
            "main" => settings_section.set(SettingsSection::Main),
            "sub" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::Redeem);
            }
            "data-controls" => settings_section.set(SettingsSection::DataControls),
            "report" => settings_section.set(SettingsSection::Report),
            "help" => settings_section.set(SettingsSection::Help),
            "about" => settings_section.set(SettingsSection::Legal),
            "archived" => settings_section.set(SettingsSection::Archived),
            "memory" => settings_section.set(SettingsSection::ImportMemory),
            "account" => settings_section.set(SettingsSection::Account),
            "alarms" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::Alarms);
            }
            "voice" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::VoiceAvatar);
            }
            "appearance" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::Appearance);
            }
            "notifications" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::Notifications);
            }
            "messaging" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::MessagingChannels);
            }
            "permissions" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::Permissions);
            }
            "browser" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::Browser);
            }
            "applock" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::AppLock);
            }
            "redeem" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::Redeem);
            }
            "connectors" => {
                settings_section.set(SettingsSection::WalletMore);
                settings_c_screen.set(SettingsCScreen::Connectors);
            }
            "credentials" => {
                settings_section.set(SettingsSection::WalletMore);
                settings_c_screen.set(SettingsCScreen::Credentials);
            }
            "devices" => {
                settings_section.set(SettingsSection::WalletMore);
                settings_c_screen.set(SettingsCScreen::Devices);
            }
            "settings-top" => {
                settings_section.set(SettingsSection::WalletMore);
                settings_c_screen.set(SettingsCScreen::SettingsTop);
            }
            "upgrade" => {
                settings_section.set(SettingsSection::WalletMore);
                settings_c_screen.set(SettingsCScreen::Upgrade);
            }
            "wallet" => {
                settings_section.set(SettingsSection::WalletMore);
                settings_c_screen.set(SettingsCScreen::Wallet);
            }
            _ => settings_section.set(SettingsSection::Main),
        }
        go_to(screen, prev, Screen::Settings);
    });

    view! {
        <div class="mews2-shell">
            <main class="mews2-content">
                // F19: every tab renders inside the same centred 430px
                // column (Chat's measured width); on a phone it is
                // full-width anyway.
                <div class="mews2-content-column">
                // F40: the scaffolding bar renders on every tab (it is how
                // Status/Settings are reached) and sticks to the top of the
                // scroll area, so it stays visible while scrolling.
                <nav class="mews2-assembly-nav mews2-assembly-nav-top" aria-label="Assembly scaffolding">
                    <span>"Assembly: "</span>
                    <button on:click=move |_| go_to(screen, prev, Screen::Status)>"Status"</button>
                    <button on:click=move |_| {
                        // F41: reopening Settings always lands on Main /
                        // Connectors, never on the last batch screen.
                        settings_section.set(SettingsSection::Main);
                        settings_c_screen.set(SettingsCScreen::Connectors);
                        settings_b_screen.set(SettingsBScreen::Redeem);
                        go_to(screen, prev, Screen::Settings);
                    }>"Settings"</button>
                </nav>
                {move || match screen.get() {
                    Screen::Chat => view! {
                        // Fix pass 9: the card and its link leave the chat
                        // view once decided (after the 250ms leave
                        // animation), so the chat returns to its normal
                        // state with the composer visible.
                        {move || {
                            if approval_visible.get() {
                                Some(view! {
                                    <NeedsApprovalLink />
                                    <ApprovalCard
                                        request=share_space_request(
                                            "Two Story House Framing Model",
                                            "two-story-house-framing-model",
                                        )
                                        on_decide=on_approval_decide
                                    />
                                })
                            } else {
                                None
                            }
                        }}
                        <ChatView />
                    }
                    .into_any(),
                    Screen::Feed => view! { <FeedScreen /> }.into_any(),
                    Screen::Ideas => view! { <IdeasTab on_navigate=navigate_drawer /> }.into_any(),
                    Screen::Goals => view! { <GoalsTab on_navigate=navigate_drawer /> }.into_any(),
                    Screen::Library => view! { <LibraryTab on_navigate=navigate_drawer /> }.into_any(),
                    Screen::Status => view! { <StatusScreen on_close=close_status approvals=approvals /> }.into_any(),
                    Screen::Settings => view! {
                        <nav class="mews2-assembly-nav" aria-label="Settings batches">
                            <button
                                class:active=move || settings_section.get() == SettingsSection::Main
                                on:click=move |_| { settings_section.set(SettingsSection::Main); reset_scroll(); }
                            >"Main"</button>
                            <button
                                class:active=move || settings_section.get() == SettingsSection::SubScreens
                                on:click=move |_| { settings_section.set(SettingsSection::SubScreens); settings_b_screen.set(SettingsBScreen::Redeem); reset_scroll(); }
                            >"Sub-screens"</button>
                            <button
                                class:active=move || settings_section.get() == SettingsSection::WalletMore
                                on:click=move |_| { settings_section.set(SettingsSection::WalletMore); reset_scroll(); }
                            >"Wallet and more"</button>
                        </nav>
                        {move || match settings_section.get() {
                            SettingsSection::Main => view! { <SettingsBatchOne on_navigate=navigate_settings on_close=close_settings /> }.into_any(),
                            SettingsSection::SubScreens => view! { <SettingsB on_navigate=navigate_settings on_close=close_settings initial_screen=settings_b_screen.get() /> }.into_any(),
                            SettingsSection::DataControls => view! { <DataControls on_navigate=navigate_settings /> }.into_any(),
                            SettingsSection::Report => view! { <ReportIssue on_close=close_settings /> }.into_any(),
                            SettingsSection::Help => view! { <HelpSupport on_navigate=navigate_settings /> }.into_any(),
                            SettingsSection::Legal => view! { <LegalInfo on_navigate=navigate_settings /> }.into_any(),
                            SettingsSection::Archived => view! { <ArchivedChats on_navigate=navigate_settings /> }.into_any(),
                            SettingsSection::ImportMemory => view! { <ImportMemory on_navigate=navigate_settings /> }.into_any(),
                            SettingsSection::Account => view! { <Mews2Account on_navigate=navigate_settings /> }.into_any(),
                            SettingsSection::WalletMore => view! {
                                <nav class="mews2-assembly-nav" aria-label="Settings batch three screens">
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Connectors
                                        on:click=move |_| { settings_c_screen.set(SettingsCScreen::Connectors); reset_scroll(); }
                                    >"Connectors"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Credentials
                                        on:click=move |_| { settings_c_screen.set(SettingsCScreen::Credentials); reset_scroll(); }
                                    >"Credentials"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Devices
                                        on:click=move |_| { settings_c_screen.set(SettingsCScreen::Devices); reset_scroll(); }
                                    >"Devices"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::SettingsTop
                                        on:click=move |_| { settings_c_screen.set(SettingsCScreen::SettingsTop); reset_scroll(); }
                                    >"Settings top"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Upgrade
                                        on:click=move |_| { settings_c_screen.set(SettingsCScreen::Upgrade); reset_scroll(); }
                                    >"Upgrade"</button>
                                    <button
                                        class:active=move || settings_c_screen.get() == SettingsCScreen::Wallet
                                        on:click=move |_| { settings_c_screen.set(SettingsCScreen::Wallet); reset_scroll(); }
                                    >"Wallet"</button>
                                </nav>
                                {move || match settings_c_screen.get() {
                                    SettingsCScreen::Connectors => view! { <ConnectorsScreen on_close=close_settings /> }.into_any(),
                                    SettingsCScreen::Credentials => view! { <SecureCredentialsStore on_close=close_settings /> }.into_any(),
                                    SettingsCScreen::Devices => view! { <DevicesScreen on_close=close_settings /> }.into_any(),
                                    SettingsCScreen::SettingsTop => view! { <SettingsTopDark on_close=close_settings /> }.into_any(),
                                    SettingsCScreen::Upgrade => view! { <UpgradeScreen on_close=close_settings /> }.into_any(),
                                    SettingsCScreen::Wallet => view! { <WalletScreen on_close=close_settings /> }.into_any(),
                                }}
                            }
                            .into_any(),
                        }}
                    }
                    .into_any(),
                }}
                </div>
            </main>
            <BottomNavbar active=active.read_only() on_select=on_select />
        </div>
    }
}
