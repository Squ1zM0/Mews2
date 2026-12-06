//! The ten Settings sub-screens of batch two, captures c13-c22.
//! Each screen is one component, named after its capture, and renders the
//! exact content of that capture: same titles, same rows, same values, same
//! toggle states. All screens render on the dark theme (F37); the
//! `.theme-dark` wrapper on c20-c22 is kept for compatibility.

use crate::components::*;
use crate::data::*;
use leptos::prelude::*;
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
                <Toggle label="Require Face ID" initial=false />
            </Card>
            <Footnote text="You’ll need to use Face ID to open the Mews2 app." />
        </div>
    }
}

/// c16. Voice and avatar. Dark. Voice is Firm Stamp; Live avatar and
/// Background calling are both ON.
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
                <ValueRow label="Voice" value="Firm Stamp" />
            </Card>
            <Card>
                <Toggle label="Live avatar" initial=true />
            </Card>
            <Card>
                <Toggle label="Background calling" initial=true />
            </Card>
            <Footnote text="Keep the call going when you switch apps or lock your screen." />
        </div>
    }
}

/// c17. Voice list. Dark. Search bar, Gender / Accent / Tone filter pills,
/// and the voice rows in capture order. Search filters by name or traits.
/// Tapping a row selects that voice; the checkmark moves to it.
#[component]
pub fn VoiceListScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let (query, set_query) = signal(String::new());
    let (selected, set_selected) = signal(SELECTED_VOICE);
    let visible = Memo::new(move |_| {
        let q = query.get().to_lowercase();
        VOICES
            .iter()
            .copied()
            .filter(|v| {
                q.is_empty()
                    || v.name.to_lowercase().contains(&q)
                    || v.traits.to_lowercase().contains(&q)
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
                <FilterPill label="Gender" options=GENDER_OPTIONS />
                <FilterPill label="Accent" options=ACCENT_OPTIONS />
                <FilterPill label="Tone" options=TONE_OPTIONS />
            </div>
            <Card>
                <For each=move || visible.get() key=|v| v.name let:voice>
                    <div
                        class="sb-row"
                        on:click=move |_| set_selected.set(voice.name)
                    >
                        <button class="sb-play" aria-label="Play sample">"▶"</button>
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
        </div>
    }
}

/// c18. Browser. Dark. One section, one red row.
#[component]
pub fn BrowserScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="sb-screen">
            <BackHeader title="Browser" on_navigate=nav on_close=close />
            <SectionLabel text="Cookies" />
            <Card>
                <div class="sb-row">
                    <span class="sb-red-card">"Clear cloud browser cookies"</span>
                </div>
            </Card>
        </div>
    }
}

/// c19. Appearance. Dark. Phone mockup, chat-theme circles, avatar
/// appearance steppers, and the Mode list with System checked.
#[component]
pub fn AppearanceScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let (theme, set_theme) = signal(0usize);
    let (mode, set_mode) = signal("System");
    let (size_idx, set_size_idx) = signal(3usize);
    let (bg_idx, set_bg_idx) = signal(0usize);
    let step = |idx: usize, len: usize, delta: isize| -> usize {
        (idx as isize + delta).rem_euclid(len as isize) as usize
    };
    view! {
        <div class="sb-screen">
            <BackHeader title="Appearance" on_navigate=nav on_close=close />
            <div class="sb-mockup" aria-hidden="true">
                <DuoAvatar size=DuoAvatarSize::Small />
                <div class="sb-mockup-bar"></div>
                <div class="sb-mockup-bar light"></div>
                <div class="sb-mockup-bar"></div>
            </div>
            <SectionLabel text="Chat theme" />
            <div class="sb-theme-row">
                {THEME_COLOURS
                    .iter()
                    .enumerate()
                    .map(|(i, colour)| {
                        view! {
                            <button
                                class="sb-theme-circle"
                                class:selected=move || theme.get() == i
                                style:background=if colour.css == "avatar" { "#ececf1" } else { colour.css }
                                aria-label=colour.label
                                on:click=move |_| set_theme.set(i)
                            >
                                {if colour.css == "avatar" { "Cobalt" } else { "" }}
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
                            on:click=move |_| set_size_idx.update(|v| *v = step(*v, AVATAR_SIZES.len(), -1))
                        >"⌃"</button>
                        {move || AVATAR_SIZES[size_idx.get()]}
                        <button
                            class="sb-stepper-btn"
                            aria-label="Larger"
                            on:click=move |_| set_size_idx.update(|v| *v = step(*v, AVATAR_SIZES.len(), 1))
                        >"⌄"</button>
                    </span>
                </div>
                <div class="sb-row">
                    <span class="sb-row-label">"Background color"</span>
                    <span class="sb-stepper">
                        <button
                            class="sb-stepper-btn"
                            aria-label="Previous"
                            on:click=move |_| set_bg_idx.update(|v| *v = step(*v, AVATAR_BACKGROUNDS.len(), -1))
                        >"⌃"</button>
                        {move || AVATAR_BACKGROUNDS[bg_idx.get()]}
                        <button
                            class="sb-stepper-btn"
                            aria-label="Next"
                            on:click=move |_| set_bg_idx.update(|v| *v = step(*v, AVATAR_BACKGROUNDS.len(), 1))
                        >"⌄"</button>
                    </span>
                </div>
            </Card>
            <SectionLabel text="Mode" />
            <Card>
                <For each=move || APPEARANCE_MODES.to_vec() key=|m| *m let:choice>
                    <div class="sb-row" on:click=move |_| set_mode.set(choice)>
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
#[component]
pub fn MessagingChannelsScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div class="sb-screen theme-dark">
            <BackHeader title="Messaging channels" on_navigate=nav on_close=close />
            <SectionLabel text="Chat with Cobalt in other messaging apps." />
            <SectionLabel text="Available" />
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
                    <span class="sb-chevron">"›"</span>
                </div>
            </Card>
        </div>
    }
}

/// c21. Notifications. Dark. One toggle, ON.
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
                <Toggle label="Allow notifications" initial=true />
            </Card>
            <Footnote text="Get notified when your agent responds or completes a task." />
        </div>
    }
}

/// c22. Permissions. Dark. Connector defaults and web access defaults both
/// sit on "Ask for some actions"; Manage permissions counts are 18, 28, 8,
/// 6, 0; Reset approvals to defaults is red.
#[component]
pub fn PermissionsScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let nav = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = on_close.unwrap_or_else(|| Callback::new(|_| {}));
    let (connector_default, set_connector_default) = signal(0usize);
    let (web_default, set_web_default) = signal(0usize);
    view! {
        <div class="sb-screen theme-dark">
            <BackHeader title="Permissions" on_navigate=nav on_close=close />
            <SectionLabel text="Connector defaults" />
            <Card>
                <div class="sb-row" on:click=move |_| set_connector_default.set(0)>
                    <span>
                        <div class="sb-radio-title">"Ask for some actions"</div>
                        <div class="sb-radio-sub">"Before every write and some read actions"</div>
                    </span>
                    {move || (connector_default.get() == 0).then(|| view! {
                        <span class="sb-check">"✓"</span>
                    })}
                </div>
                <div class="sb-row" on:click=move |_| set_connector_default.set(1)>
                    <span>
                        <div class="sb-radio-title">"Always ask"</div>
                        <div class="sb-radio-sub">"Before any action"</div>
                    </span>
                    {move || (connector_default.get() == 1).then(|| view! {
                        <span class="sb-check">"✓"</span>
                    })}
                </div>
            </Card>
            <SectionLabel text="Web access defaults" />
            <Card>
                <div class="sb-row" on:click=move |_| set_web_default.set(0)>
                    <span>
                        <div class="sb-radio-title">"Ask for some actions"</div>
                        <div class="sb-radio-sub">"When your information may be shared or the website is unfamiliar"</div>
                    </span>
                    {move || (web_default.get() == 0).then(|| view! {
                        <span class="sb-check">"✓"</span>
                    })}
                </div>
                <div class="sb-row" on:click=move |_| set_web_default.set(1)>
                    <span>
                        <div class="sb-radio-title">"Always ask"</div>
                        <div class="sb-radio-sub">"Ask before accessing any website"</div>
                    </span>
                    {move || (web_default.get() == 1).then(|| view! {
                        <span class="sb-check">"✓"</span>
                    })}
                </div>
            </Card>
            <SectionLabel text="Manage permissions" />
            <Card>
                <For each=move || PERMISSION_COUNTS.to_vec() key=|p| p.label let:entry>
                    <CountRow label=entry.label count=entry.count />
                </For>
            </Card>
            <Card>
                <div class="sb-row">
                    <span class="sb-danger">"Reset approvals to defaults"</span>
                </div>
            </Card>
        </div>
    }
}
