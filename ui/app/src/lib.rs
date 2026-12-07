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
//! - Chat tab: the approval card now renders inside `ChatView`'s message
//!   flow (fix pass 13, fixer 1); the app no longer mounts it above the
//!   header (finding #6). The live Approvals history the Status screen
//!   reads is still owned here, seeded from `SAMPLE_APPROVALS`.
//! - Feed tab: FeedScreen. Ideas tab: IdeasTab. Goals tab: GoalsTab.
//!   Library tab: LibraryTab.
//! - Status screen (tap-avatar destination, c40-c44) and Settings (all
//!   three batches) are not bottom tabs in Muse. Fix pass 13 removed the
//!   assembly scaffolding nav row that used to reach them (finding #1):
//!   they are now reached through the drawers — the chat drawer
//!   (`ChatView`'s `on_drawer_navigate`) and the tabs `NavDrawer` —
//!   which call the same `go_to` screen switching the bar used.

use std::time::Duration;

use leptos::leptos_dom::helpers::set_timeout_with_handle;
use leptos::prelude::*;
use mews2_approval_card::ApprovalDecision;
use wasm_bindgen::JsCast;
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
use mews2_shared::{copy_to_clipboard, ApprovalIcon, ApprovalItem, StatusScreen, SAMPLE_APPROVALS};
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
    /// Status and Settings are not tabs, so they return `None` — and
    /// fix pass 13 (#4) hides the bottom navbar entirely on those
    /// screens, so no stale tab pill can show while one is up.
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
    // Fix pass 13 (#6): the app no longer mounts the approval card or
    // its "Needs approval" link above the header. Fixer 1 renders the
    // card inside ChatView's message flow and the link inside the header
    // pill, and ChatView reports the decision through
    // `on_approval_decide`. The app records it here first (fix pass 9
    // behavior), newest row on top of the live Approvals history the
    // Status screen reads; ChatView itself removes the card after its
    // ~250ms leave animation, so the app no longer owns any timer.
    let approvals = RwSignal::new(SAMPLE_APPROVALS.to_vec());
    let on_approval_decide = Callback::new(move |decision: ApprovalDecision| {
        // Allow and Deny both get a history row; the outcome wording
        // matches the c41 rows. Pending is not a decision; ignore it.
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
    // Fix pass 13 (#3): the chat drawer's destination keys, wired to the
    // app's real screens. `ChatView` fires `on_drawer_navigate:
    // Callback<String>` with "new-chat" | "search" | "status" |
    // "settings". Status/Settings land on their screens the
    // same way the tabs drawer and the removed assembly bar did
    // (Settings always reopens on Main). "new-chat" lands on the Chat
    // tab — starting a fresh conversation is function phase (no
    // chat-list state exists yet), and the navigation itself is the
    // visible frame feedback. "search" has no search surface yet
    // (finding #12 scope): it lands on Chat, the surface search will
    // live in, rather than silently doing nothing.
    let on_drawer_navigate = Callback::new(move |key: String| {
        match key.as_str() {
            "new-chat" | "search" => {
                active.set(Tab::Chat);
                go_to(screen, prev, Screen::Chat);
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
    // Fix pass 13 (#20, fixer 3): the Status Share button opens a real
    // share sheet — the native Web Share API (`navigator.share`), which
    // on Freddy's iPhone opens the iOS share sheet. The payload is only
    // the app title and the current page URL; no status text is claimed
    // or invented, and no capture shows a share-sheet payload. The call
    // goes through `Reflect`, not the typed `ShareData` binding: that
    // binding needs a web-sys feature no crate in the tree enables, and
    // the app manifest is outside this fixer's file list — the Reflect
    // call is the same `navigator.share({title, url})` the typed
    // binding would make, and `web_sys` re-exports `js_sys`, so no new
    // dependency is needed. Where the API is absent or refuses the
    // payload, the fallback copies the page URL to the clipboard (real
    // effect, via the shared helper, which reports the true outcome)
    // and shows a toast note for 3s — never a silent no-op, never a
    // fake "shared" state.
    let share_note = RwSignal::new(None::<&'static str>);
    let on_share = Callback::new(move |_| {
        let note = share_note;
        let fallback = move |url: String| {
            copy_to_clipboard(
                &url,
                Callback::new(move |ok| {
                    note.set(Some(if ok {
                        "Share sheet isn't available here — link copied."
                    } else {
                        "Share sheet isn't available here — couldn't copy the link."
                    }));
                    let _ = set_timeout_with_handle(
                        move || note.set(None),
                        Duration::from_millis(3000),
                    );
                }),
            );
        };
        let Some(window) = web_sys::window() else {
            return;
        };
        let url = window.location().href().unwrap_or_default();
        let navigator = window.navigator();
        let nav_js: &JsValue = navigator.as_ref();
        // Presence check first: `navigator.share` is undefined on
        // browsers without Web Share, and calling `canShare` there
        // would throw.
        let Ok(share_fn) =
            web_sys::js_sys::Reflect::get(nav_js, &JsValue::from_str("share"))
        else {
            fallback(url);
            return;
        };
        if !share_fn.is_function() {
            fallback(url);
            return;
        }
        let data = web_sys::js_sys::Object::new();
        let _ = web_sys::js_sys::Reflect::set(
            &data,
            &JsValue::from_str("title"),
            &JsValue::from_str("Mews2"),
        );
        let _ = web_sys::js_sys::Reflect::set(
            &data,
            &JsValue::from_str("url"),
            &JsValue::from_str(&url),
        );
        // `canShare` guard on the same Reflect path; a refusal (or a
        // missing `canShare`) falls back to the clipboard copy.
        let can_share = web_sys::js_sys::Reflect::get(nav_js, &JsValue::from_str("canShare"))
            .ok()
            .filter(|f| f.is_function())
            .and_then(|f| {
                web_sys::js_sys::Reflect::apply(
                    f.unchecked_ref::<web_sys::js_sys::Function>(),
                    nav_js,
                    &web_sys::js_sys::Array::of1(&data),
                )
                .ok()
            })
            .and_then(|v| v.as_bool());
        if can_share == Some(false) {
            fallback(url);
            return;
        }
        // The returned promise settles when the sheet closes; a user
        // dismissing it rejects it, which is fine to drop.
        let _ = web_sys::js_sys::Reflect::apply(
            share_fn.unchecked_ref::<web_sys::js_sys::Function>(),
            nav_js,
            &web_sys::js_sys::Array::of1(&data),
        );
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
            // Fix pass 13 (#15, fixer 3): the Voice row navigates with
            // key "voicelist" (exact arm from settings-b/src/lib.rs).
            // SettingsB itself intercepts the key locally when the row
            // is tapped inside it; this arm covers routes arriving
            // from outside SettingsB.
            "voicelist" => {
                settings_section.set(SettingsSection::SubScreens);
                settings_b_screen.set(SettingsBScreen::VoiceList);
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
                // Fix pass 13 (#1): the sticky "Assembly: Status /
                // Settings" scaffolding bar is gone from every tab,
                // including Chat. Status/Settings are reached through
                // the chat drawer (on_drawer_navigate, #3), the tabs
                // NavDrawer, and tapping the avatar pair in the chat
                // header (on_avatar_tap below, wired to Status).
                {move || match screen.get() {
                    Screen::Chat => view! {
                        // Fix pass 13 (#6): the approval card and its
                        // "Needs approval" link no longer render above
                        // the header here; fixer 1 renders them inside
                        // ChatView (message flow / header pill).
                        <ChatView
                            on_drawer_navigate=on_drawer_navigate
                            on_approval_decide=on_approval_decide
                            on_avatar_tap=Callback::new(move |_| go_to(screen, prev, Screen::Status))
                        />
                    }
                    .into_any(),
                    Screen::Feed => view! { <FeedScreen on_navigate=navigate_drawer /> }.into_any(),
                    Screen::Ideas => view! { <IdeasTab on_navigate=navigate_drawer /> }.into_any(),
                    Screen::Goals => view! { <GoalsTab on_navigate=navigate_drawer /> }.into_any(),
                    Screen::Library => view! { <LibraryTab on_navigate=navigate_drawer /> }.into_any(),
                    Screen::Status => view! { <StatusScreen on_close=close_status on_share=on_share approvals=approvals /> }.into_any(),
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
                                    SettingsCScreen::Connectors => view! { <ConnectorsScreen on_close=close_settings on_navigate=navigate_settings /> }.into_any(),
                                    SettingsCScreen::Credentials => view! { <SecureCredentialsStore on_close=close_settings on_navigate=navigate_settings /> }.into_any(),
                                    SettingsCScreen::Devices => view! { <DevicesScreen on_close=close_settings on_navigate=navigate_settings /> }.into_any(),
                                    SettingsCScreen::SettingsTop => view! { <SettingsTopDark on_close=close_settings on_navigate=navigate_settings /> }.into_any(),
                                    SettingsCScreen::Upgrade => view! { <UpgradeScreen on_close=close_settings on_navigate=navigate_settings /> }.into_any(),
                                    SettingsCScreen::Wallet => view! { <WalletScreen on_close=close_settings on_navigate=navigate_settings /> }.into_any(),
                                }}
                            }
                            .into_any(),
                        }}
                    }
                    .into_any(),
                }}
                </div>
            </main>
            // Fix pass 13 (#4): the bottom navbar shows only on real tabs.
            // Status and Settings are not tabs (captures c3–c5, c40–c44
            // show no navbar there), so it unmounts on those screens
            // instead of leaving the last tab's pill highlighted — the
            // active pill can never lie about a screen that is not a tab.
            <Show when=move || screen.get().tab().is_some()>
                <BottomNavbar active=active.read_only() on_select=on_select />
            </Show>
            // Fix pass 13 (#20): fallback note for the Status share
            // button, shown only when the native share sheet is
            // unavailable (the sheet itself is the feedback on iOS).
            // Inline styles: this toast must render with no dependency
            // on any stylesheet. Clears after 3s.
            {move || share_note.get().map(|text| view! {
                <div role="status" style="position:fixed;left:16px;right:16px;bottom:96px;z-index:60;background:#2c2c2e;color:#ffffff;border-radius:12px;padding:12px 16px;font-size:15px;line-height:1.4;text-align:center;box-shadow:0 8px 24px rgba(0,0,0,0.4);">{text}</div>
            })}
        </div>
    }
}
