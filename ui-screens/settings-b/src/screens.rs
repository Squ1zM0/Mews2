//! The ten Settings sub-screens of batch two, captures c13-c22.
//! Each screen is one component, named after its capture, and renders the
//! exact content of that capture: same titles, same rows, same values, same
//! toggle states. All screens render on the dark theme (F37); the
//! `.theme-dark` wrapper on c20-c22 is kept for compatibility.

use crate::components::*;
use crate::data::*;
use leptos::prelude::*;
use mews2_shared::persisted_string;
use mews2_shared::{DuoAvatar, DuoAvatarSize};

/// c13. Redeem invite code. Dark. No input field and no button: the code
/// was already redeemed, so the screen only says so.
#[component]
pub fn RedeemScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="sb-screen">
            <BackHeader title="Redeem invite code" on_navigate=nav on_close=close />
            <div class="sb-gift" aria-hidden="true">
                <div class="sb-gift-bow"></div>
                <div class="sb-gift-box"></div>
                <div class="sb-gift-ribbon-v"></div>
                <div class="sb-gift-ribbon-h"></div>
            </div>
            <div class="sb-center-title">"Referral code already redeemed"</div>
            <div class="sb-center-sub">"You’ve already redeemed a referral code."</div>
        </div>
    }
}

/// c14. Alarms. Dark. Empty state only.
#[component]
pub fn AlarmsScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="sb-screen">
            <BackHeader title="Alarms" on_navigate=nav on_close=close />
            <div class="sb-empty">
                "No alarms or timers yet. Ask Cobalt to set one and it will show up here."
            </div>
        </div>
    }
}

/// c15. App lock. Dark. Require Face ID toggle OFF.
/// Fix pass 13, #27: the toggle is persisted via the shared store.
/// Face ID enforcement itself is OS/backend work — this toggle only
/// persists the preference; it does not (and cannot) enforce the lock
/// from the frame.
#[component]
pub fn AppLockScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="sb-screen">
            <BackHeader title="App lock" on_navigate=nav on_close=close />
            <Card>
                <Toggle label="Require Face ID" initial=false key="toggle.app-lock-face-id" />
            </Card>
            <Footnote text="You’ll need to use Face ID to open the Mews2 app." />
        </div>
    }
}

/// c16. Voice and avatar. Dark. Voice is Firm Stamp; Live avatar and
/// Background calling are both ON.
/// Fix pass 13, #15: the Voice row navigates to the Voice list
/// (key "voicelist", intercepted by the SettingsB router in lib.rs;
/// the app still needs the one-line "voicelist" arm in its
/// navigate_settings to route it from outside this crate). #27: both
/// toggles persist.
#[component]
pub fn VoiceAvatarScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="sb-screen">
            <BackHeader title="Voice & avatar" on_navigate=nav on_close=close />
            <DuoAvatar size=DuoAvatarSize::Medium />
            <Card>
                <ValueRow
                    label="Voice"
                    value="Firm Stamp"
                    on_click=Callback::new(move |_| nav.run("voicelist"))
                />
            </Card>
            <Card>
                <Toggle label="Live avatar" initial=true key="toggle.live-avatar" />
            </Card>
            <Card>
                <Toggle label="Background calling" initial=true key="toggle.background-calling" />
            </Card>
            <Footnote text="Keep the call going when you switch apps or lock your screen." />
        </div>
    }
}

/// c17. Voice list. Dark. Search bar, Gender / Accent / Tone filter pills,
/// and the voice rows in capture order. Search filters by name or traits.
/// Tapping a row selects that voice; the checkmark moves to it.
/// Fix pass 13, #15: the Gender/Accent/Tone pills filter the list for
/// real (trait-token match against the capture trait lines). Play
/// sample is a playing-state toggle only: no sample audio is bundled
/// in this build, so there is nothing to play — the button shows the
/// playing state and a footnote says so. #56: zero matches render the
/// shared empty state ("No voices found").
#[component]
pub fn VoiceListScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let (query, set_query) = signal(String::new());
    let (selected, set_selected) = signal(SELECTED_VOICE);
    let (gender, set_gender) = signal("Any");
    let (accent, set_accent) = signal("Any");
    let (tone, set_tone) = signal("Any");
    let (playing, set_playing) = signal(None::<&'static str>);
    let matches = |voice: &Voice, choice: &str| -> bool {
        choice == "Any" || voice.traits.split(", ").any(|t| t == choice)
    };
    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        let g = gender.get();
        let a = accent.get();
        let t = tone.get();
        VOICES
            .iter()
            .copied()
            .filter(|v| {
                (q.is_empty()
                    || v.name.to_lowercase().contains(&q)
                    || v.traits.to_lowercase().contains(&q))
                    && matches(v, g)
                    && matches(v, a)
                    && matches(v, t)
            })
            .collect::<Vec<_>>()
    });
    view! {
        <div class="sb-screen">
            <BackHeader title="Voice" on_navigate=nav on_close=close />
            <div class="sb-search">
                <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="#e5e5ea" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <circle cx="11" cy="11" r="8" />
                    <line x1="21" y1="21" x2="16.65" y2="16.65" />
                </svg>
                <input
                    type="search"
                    placeholder="Search voices"
                    prop:value=move || query.get()
                    on:input=move |ev| set_query.set(event_target_value(&ev))
                />
            </div>
            <div style="display:flex; gap:10px; padding: 0 16px;">
                <FilterPill label="Gender" options=GENDER_OPTIONS on_select=Callback::new(move |c| set_gender.set(c)) />
                <FilterPill label="Accent" options=ACCENT_OPTIONS on_select=Callback::new(move |c| set_accent.set(c)) />
                <FilterPill label="Tone" options=TONE_OPTIONS on_select=Callback::new(move |c| set_tone.set(c)) />
            </div>
            {move || {
                let rows = visible.get();
                if rows.is_empty() {
                    view! { <p class="mews-empty-state">"No voices found"</p> }.into_any()
                } else {
                    view! {
                        <Card>
                            <For each=move || rows.clone() key=|v| v.name let:voice>
                                <div
                                    class="sb-row"
                                    on:click=move |_| set_selected.set(voice.name)
                                >
                                    <button
                                        class="sb-play"
                                        aria-label="Play sample"
                                        on:click=move |ev| {
                                            ev.stop_propagation();
                                            set_playing.update(|p| {
                                                *p = if *p == Some(voice.name) { None } else { Some(voice.name) };
                                            });
                                        }
                                    >
                                        {move || if playing.get() == Some(voice.name) { "❚❚" } else { "▶" }}
                                    </button>
                                    <span style="flex:1;">
                                        <div class="sb-voice-name">{voice.name}</div>
                                        <div class="sb-voice-traits">{voice.traits}</div>
                                    </span>
                                    {move || (selected.get() == voice.name).then(|| view! {
                                        <span class="sb-check">"✓"</span>
                                    })}
                                </div>
                            </For>
                        </Card>
                    }.into_any()
                }
            }}
            <Footnote text="No sample audio is bundled in this build — the play button shows the playing state only." />
        </div>
    }
}

/// c18. Browser. Dark. One section, one red row.
/// Fix pass 13, #44: the row is tappable now. No capture shows its
/// destination, so it opens a simple local screen (in-screen state):
/// a confirm step, then a local confirmation. Clearing the real cloud
/// browser cookies needs the backend.
#[component]
pub fn BrowserScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let (confirming, set_confirming) = signal(false);
    let (cleared, set_cleared) = signal(false);
    view! {
        <div class="sb-screen">
            <BackHeader title="Browser" on_navigate=nav on_close=close />
            <SectionLabel text="Cookies" />
            <Card>
                <div class="sb-row">
                    <button
                        type="button"
                        class="sb-red-card"
                        style="background:transparent; border:none; padding:0; text-align:left;"
                        on:click=move |_| set_confirming.set(true)
                    >
                        "Clear cloud browser cookies"
                    </button>
                </div>
            </Card>
            {move || confirming.get().then(|| view! {
                <Card>
                    <p class="sb-radio-title">"Clear cloud browser cookies?"</p>
                    <p class="sb-radio-sub">"This signs Cobalt out of sites it browsed for you."</p>
                    <div style="display:flex; gap:12px; margin-top:16px;">
                        <button
                            class="sb-pill"
                            on:click=move |_| {
                                set_cleared.set(true);
                                set_confirming.set(false);
                            }
                        >
                            "Clear cookies"
                        </button>
                        <button
                            class="sb-pill"
                            on:click=move |_| set_confirming.set(false)
                        >
                            "Cancel"
                        </button>
                    </div>
                </Card>
            })}
            {move || cleared.get().then(|| view! {
                <Footnote text="Cookies cleared in this frame. Clearing the real cloud browser cookies needs the backend." />
            })}
        </div>
    }
}

/// c19. Appearance. Dark. Phone mockup, chat-theme circles, avatar
/// appearance steppers, and the Mode list with System checked.
/// Fix pass 13, #26: the controls are wired for real now, and nothing
/// writes a signal nobody reads:
/// - Size stepper: persisted; applies immediately as the screen root
///   font-size (Small 15px / Medium 17px / Large 19px / Extra large
///   21px) and as the mockup avatar size (Small/Medium/Large;
///   Extra large maps to Large — DuoAvatarSize has no Extra large).
///   Most rows use px sizes, so the root font-size effect is subtle;
///   the mockup avatar is the visible one.
/// - Background stepper: persisted; "Dark" applies a dark background
///   class to the mockup (real). "Light" is HELD (#57): selecting it
///   shows a held note and applies nothing. "System" is the default.
/// - Theme circles: persisted; the chosen colour tints the mockup
///   chat bars immediately (the full chat-theme application lives in
///   theme.rs / the backend and is not claimed here).
/// - Mode: persisted; Dark applies (the screen is already dark, so
///   there is no visible change to show); Light is HELD (#57) and
///   selecting it shows the held note; System is the default.
#[component]
pub fn AppearanceScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let size = persisted_string("appearance.avatar-size", "Extra large");
    let bg = persisted_string("appearance.avatar-background", "System");
    let theme = persisted_string("appearance.theme", "Avatar");
    let mode = persisted_string("appearance.mode", "System");
    let step = |current: &str, options: &[&'static str], delta: isize| -> &'static str {
        let idx = options.iter().position(|o| *o == current).unwrap_or(0);
        options[(idx as isize + delta).rem_euclid(options.len() as isize) as usize]
    };
    let size_px = move || match size.get().as_str() {
        "Small" => "15px",
        "Medium" => "17px",
        "Large" => "19px",
        _ => "21px",
    };
    let avatar_size = move || match size.get().as_str() {
        "Small" => DuoAvatarSize::Small,
        "Medium" => DuoAvatarSize::Medium,
        _ => DuoAvatarSize::Large,
    };
    let theme_css = move || {
        THEME_COLOURS
            .iter()
            .find(|c| c.label == theme.get())
            .map(|c| c.css)
            .unwrap_or("avatar")
    };
    let bar_bg = move || {
        let css = theme_css();
        if css == "avatar" {
            "#c9c9d6".to_string()
        } else {
            css.to_string()
        }
    };
    view! {
        <div class="sb-screen" style:font-size=size_px>
            <BackHeader title="Appearance" on_navigate=nav on_close=close />
            <div
                class="sb-mockup"
                class:dark-bg=move || bg.get() == "Dark"
                aria-hidden="true"
            >
                {move || view! { <DuoAvatar size=avatar_size() /> }}
                <div class="sb-mockup-bar" style:background=bar_bg></div>
                <div class="sb-mockup-bar light" style:background=bar_bg></div>
                <div class="sb-mockup-bar" style:background=bar_bg></div>
            </div>
            {move || (bg.get() == "Light" || mode.get() == "Light").then(|| view! {
                <Footnote text="Light mode is held for a later pass (#57) — selecting Light applies nothing yet." />
            })}
            <SectionLabel text="Chat theme" />
            <div class="sb-theme-row">
                {THEME_COLOURS
                    .iter()
                    .map(|colour| {
                        let label = colour.label;
                        let css = colour.css;
                        view! {
                            <button
                                class="sb-theme-circle"
                                class:selected=move || theme.get() == label
                                style:background=if css == "avatar" { "#ececf1" } else { css }
                                aria-label=label
                                on:click=move |_| theme.set(label.to_string())
                            >
                                {if css == "avatar" { "Cobalt" } else { "" }}
                            </button>
                        }
                    })
                    .collect::<Vec<_>>()}
            </div>
            <SectionLabel text="Avatar appearance" />
            <Card>
                <div class="sb-row">
                    <span class="sb-row-label">"Size"</span>
                    <span class="sb-stepper">
                        <button
                            class="sb-stepper-btn"
                            aria-label="Smaller"
                            on:click=move |_| {
                                let next = step(&size.get(), AVATAR_SIZES, -1);
                                size.set(next.to_string());
                            }
                        >"⌃"</button>
                        {move || size.get()}
                        <button
                            class="sb-stepper-btn"
                            aria-label="Larger"
                            on:click=move |_| {
                                let next = step(&size.get(), AVATAR_SIZES, 1);
                                size.set(next.to_string());
                            }
                        >"⌄"</button>
                    </span>
                </div>
                <div class="sb-row">
                    <span class="sb-row-label">"Background color"</span>
                    <span class="sb-stepper">
                        <button
                            class="sb-stepper-btn"
                            aria-label="Previous"
                            on:click=move |_| {
                                let next = step(&bg.get(), AVATAR_BACKGROUNDS, -1);
                                bg.set(next.to_string());
                            }
                        >"⌃"</button>
                        {move || bg.get()}
                        <button
                            class="sb-stepper-btn"
                            aria-label="Next"
                            on:click=move |_| {
                                let next = step(&bg.get(), AVATAR_BACKGROUNDS, 1);
                                bg.set(next.to_string());
                            }
                        >"⌄"</button>
                    </span>
                </div>
            </Card>
            <SectionLabel text="Mode" />
            <Card>
                <For each=move || APPEARANCE_MODES.to_vec() key=|m| *m let:choice>
                    <div
                        class="sb-row"
                        on:click=move |_| mode.set(choice.to_string())
                    >
                        <span class="sb-row-label">{choice}</span>
                        {move || (mode.get() == choice).then(|| view! {
                            <span class="sb-check">"✓"</span>
                        })}
                    </div>
                </For>
            </Card>
        </div>
    }
}

/// c20. Messaging channels. Dark. WhatsApp is the only available channel.
/// Fix pass 13, #44: the WhatsApp row is tappable now. No capture
/// shows its destination, so it opens a simple local screen
/// (in-screen state) with a persisted toggle. Linking WhatsApp for
/// real needs the backend.
#[component]
pub fn MessagingChannelsScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let (detail_open, set_detail_open) = signal(false);
    view! {
        <div class="sb-screen theme-dark">
            <BackHeader title="Messaging channels" on_navigate=nav on_close=close />
            {move || if detail_open.get() {
                view! {
                    <div>
                        <SectionLabel text="WhatsApp" />
                        <Card>
                            <div class="sb-row">
                                <span style="display:flex; align-items:center; gap:14px;">
                                    <span class="sb-whatsapp" aria-hidden="true">
                                        <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                            <path d="M21 11.5a8.5 8.5 0 0 1-12.4 7.5L3 21l2-5.6A8.5 8.5 0 1 1 21 11.5z" />
                                            <path d="M9 9.5c.5 2.5 3 5 5.5 5.5l1-1.5-2-1-1 .5c-.8-.5-1.5-1.2-2-2l.5-1-1-2z" fill="#fff" stroke="none" />
                                        </svg>
                                    </span>
                                    <span class="sb-row-label">"WhatsApp"</span>
                                </span>
                            </div>
                            <Toggle label="Chat with Cobalt on WhatsApp" initial=false key="toggle.messaging-whatsapp" />
                        </Card>
                        <Footnote text="Linking WhatsApp needs the backend — this toggle is a local preview." />
                        <div style="padding: 0 16px;">
                            <button
                                class="sb-pill"
                                on:click=move |_| set_detail_open.set(false)
                            >
                                "Back to messaging channels"
                            </button>
                        </div>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div>
                        <SectionLabel text="Chat with Cobalt in other messaging apps." />
                        <SectionLabel text="Available" />
                        <Card>
                            <button
                                type="button"
                                class="sb-row"
                                style="width:100%; text-align:left; background:transparent; border:none; cursor:pointer; padding-left:0; padding-right:0;"
                                on:click=move |_| set_detail_open.set(true)
                            >
                                <span style="display:flex; align-items:center; gap:14px;">
                                    <span class="sb-whatsapp" aria-hidden="true">
                                        <svg width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                            <path d="M21 11.5a8.5 8.5 0 0 1-12.4 7.5L3 21l2-5.6A8.5 8.5 0 1 1 21 11.5z" />
                                            <path d="M9 9.5c.5 2.5 3 5 5.5 5.5l1-1.5-2-1-1 .5c-.8-.5-1.5-1.2-2-2l.5-1-1-2z" fill="#fff" stroke="none" />
                                        </svg>
                                    </span>
                                    <span class="sb-row-label">"WhatsApp"</span>
                                </span>
                                <span class="sb-chevron">"›"</span>
                            </button>
                        </Card>
                    </div>
                }.into_any()
            }}
        </div>
    }
}

/// c21. Notifications. Dark. One toggle, ON.
/// Fix pass 13, #27: the toggle is persisted via the shared store.
#[component]
pub fn NotificationsScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="sb-screen theme-dark">
            <BackHeader title="Notifications" on_navigate=nav on_close=close />
            <Card>
                <Toggle label="Allow notifications" initial=true key="toggle.allow-notifications" />
            </Card>
            <Footnote text="Get notified when your agent responds or completes a task." />
        </div>
    }
}

/// Storage key for one Manage-permissions category toggle.
fn perm_key(label: &str) -> &'static str {
    match label {
        "Connectors" => "toggle.permissions-connectors-ask",
        "Websites" => "toggle.permissions-websites-ask",
        "Spaces" => "toggle.permissions-spaces-ask",
        "Scheduled tasks" => "toggle.permissions-scheduled-tasks-ask",
        _ => "toggle.permissions-direct-network-ask",
    }
}

/// c22. Permissions. Dark. Connector defaults and web access defaults both
/// sit on "Ask for some actions"; Manage permissions counts are 18, 28, 8,
/// 6, 0; Reset approvals to defaults is red.
/// Fix pass 13, #43: each count row opens a simple manage screen
/// (in-screen state) with a working toggle, persisted via the shared
/// store. The two defaults are persisted too. "Reset approvals to
/// defaults" opens a confirmation dialog; confirming resets the
/// defaults and every manage-screen toggle to their defaults for real
/// (local state only — the server-side approval state needs the
/// backend).
#[component]
pub fn PermissionsScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let connector_default = persisted_string("permissions.connector-default", "0");
    let web_default = persisted_string("permissions.web-default", "0");
    let manage = RwSignal::new(None::<&'static str>);
    let (show_reset, set_show_reset) = signal(false);
    let (reset_done, set_reset_done) = signal(false);
    // Reset is only reachable from the list view (never while a manage
    // view is open), so the manage view can safely create its toggle
    // fresh from the store each time it opens — after a reset the keys
    // are gone and it re-seeds from the default (ask first).
    let reset_all = move || {
        connector_default.set("0".to_string());
        web_default.set("0".to_string());
        for entry in PERMISSION_COUNTS {
            mews2_shared::remove_key(perm_key(entry.label));
        }
        set_reset_done.set(true);
    };
    view! {
        <div class="sb-screen theme-dark">
            <BackHeader title="Permissions" on_navigate=nav on_close=close />
            <mews2_shared::ToggleStyles />
            {move || match manage.get() {
                Some(label) => {
                    let count = PERMISSION_COUNTS
                        .iter()
                        .find(|p| p.label == label)
                        .map(|p| p.count)
                        .unwrap_or(0);
                    let toggle = mews2_shared::persisted_bool(perm_key(label), true);
                    let ask_label = format!("Ask before {label} actions");
                    view! {
                        <div>
                            <SectionLabel text="Manage permissions" />
                            <Card>
                                <div class="sb-row">
                                    <span class="sb-row-label">{label}</span>
                                    <span class="sb-row-value">{count}</span>
                                </div>
                                <div class="sb-row">
                                    <span class="sb-row-label">{ask_label}</span>
                                    <mews2_shared::Toggle on=toggle />
                                </div>
                            </Card>
                            <Footnote text="Per-item approvals are decided when Cobalt asks (backend). This toggle is a local preview." />
                            <div style="padding: 0 16px;">
                                <button
                                    class="sb-pill"
                                    on:click=move |_| manage.set(None)
                                >
                                    "Back to Permissions"
                                </button>
                            </div>
                        </div>
                    }.into_any()
                }
                None => view! {
                    <div>
                        <SectionLabel text="Connector defaults" />
                        <Card>
                            <div class="sb-row" on:click=move |_| connector_default.set("0".to_string())>
                                <span>
                                    <div class="sb-radio-title">"Ask for some actions"</div>
                                    <div class="sb-radio-sub">"Before every write and some read actions"</div>
                                </span>
                                {move || (connector_default.get() == "0").then(|| view! {
                                    <span class="sb-check">"✓"</span>
                                })}
                            </div>
                            <div class="sb-row" on:click=move |_| connector_default.set("1".to_string())>
                                <span>
                                    <div class="sb-radio-title">"Always ask"</div>
                                    <div class="sb-radio-sub">"Before any action"</div>
                                </span>
                                {move || (connector_default.get() == "1").then(|| view! {
                                    <span class="sb-check">"✓"</span>
                                })}
                            </div>
                        </Card>
                        <SectionLabel text="Web access defaults" />
                        <Card>
                            <div class="sb-row" on:click=move |_| web_default.set("0".to_string())>
                                <span>
                                    <div class="sb-radio-title">"Ask for some actions"</div>
                                    <div class="sb-radio-sub">"When your information may be shared or the website is unfamiliar"</div>
                                </span>
                                {move || (web_default.get() == "0").then(|| view! {
                                    <span class="sb-check">"✓"</span>
                                })}
                            </div>
                            <div class="sb-row" on:click=move |_| web_default.set("1".to_string())>
                                <span>
                                    <div class="sb-radio-title">"Always ask"</div>
                                    <div class="sb-radio-sub">"Ask before accessing any website"</div>
                                </span>
                                {move || (web_default.get() == "1").then(|| view! {
                                    <span class="sb-check">"✓"</span>
                                })}
                            </div>
                        </Card>
                        <SectionLabel text="Manage permissions" />
                        <Card>
                            <For each=move || PERMISSION_COUNTS.to_vec() key=|p| p.label let:entry>
                                <CountRow
                                    label=entry.label
                                    count=entry.count
                                    on_click=Callback::new(move |_| manage.set(Some(entry.label)))
                                />
                            </For>
                        </Card>
                        <Card>
                            <div class="sb-row">
                                <button
                                    type="button"
                                    class="sb-danger"
                                    style="background:transparent; border:none; padding:0; cursor:pointer; font-size:19px;"
                                    on:click=move |_| set_show_reset.set(true)
                                >
                                    "Reset approvals to defaults"
                                </button>
                            </div>
                        </Card>
                        {move || reset_done.get().then(|| view! {
                            <Footnote text="Approvals reset to defaults (local state)." />
                        })}
                    </div>
                }.into_any(),
            }}
            {move || show_reset.get().then(|| view! {
                <div
                    style="position:fixed; inset:0; background:rgba(0,0,0,.6); display:flex; align-items:flex-end; justify-content:center; z-index:50;"
                    on:click=move |_| set_show_reset.set(false)
                >
                    <div
                        style="width:100%; max-width:480px; background:#1c1c1e; border-radius:24px 24px 0 0; padding:20px 20px 32px;"
                        role="dialog"
                        aria-label="Reset approvals to defaults?"
                        on:click=move |ev| ev.stop_propagation()
                    >
                        <h2 style="font-size:22px; font-weight:700; margin:0 0 8px;">"Reset approvals to defaults?"</h2>
                        <p class="sb-radio-sub">"Connector and web defaults return to “Ask for some actions”, and every manage-permissions toggle returns to asking first. Server-side approvals are untouched."</p>
                        <div style="display:flex; gap:12px; margin-top:20px;">
                            <button class="sb-pill" style="flex:1; justify-content:center;" on:click=move |_| set_show_reset.set(false)>"Cancel"</button>
                            <button
                                class="sb-pill"
                                style="flex:1; justify-content:center;"
                                on:click=move |_| {
                                    reset_all();
                                    set_show_reset.set(false);
                                }
                            >
                                "Reset"
                            </button>
                        </div>
                    </div>
                </div>
            })}
        </div>
    }
}
