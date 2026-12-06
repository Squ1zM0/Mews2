//! Mews2 chat UI and composer, cloned from Muse iOS capture c1
//! (MASTER.xml `ui_capture`, Muse v18.3.0, iPhone 17 Pro).
//!
//! Components in this crate:
//! - `ChatHeader`: hamburger in a dark circle left, Cobalt avatar centered
//!   with the name in a pill below it, phone icon plus three dots in a pill
//!   at right.
//! - `AssistantBubble`: dark grey rounded bubble, white text.
//! - `UserBubble`: the user's own message. Not visible in c1; styled from
//!   the dark theme, right aligned.
//! - `OptionsWidget`: dashed rounded rectangle buttons, white text.
//! - `Composer`: dark pill, plus icon left, microphone right.
//! - `ChatView`: header + message list + composer, the full chat screen.
//!
//! The demo messages in `ChatView` are the verbatim text visible in c1.
//! Exact pixel values are not in the source docs; sizes here are the
//! closest approximation from the capture (see style.css).

use leptos::leptos_dom::helpers::{set_timeout_with_handle, window_event_listener, TimeoutHandle};
use leptos::prelude::*;
use leptos::ev;
use std::time::Duration;
#[cfg(feature = "standalone-demo")]
use wasm_bindgen::prelude::*;

/// Mount the chat screen. Entry point for the standalone Trunk CSR demo only.
/// Gated behind `standalone-demo`: the assembled app in ui/app owns the
/// single start function, and a second start export breaks wasm-bindgen.
#[cfg(feature = "standalone-demo")]
#[wasm_bindgen(start)]
pub fn start() {
    mount_to_body(ChatView);
}

/// One chat message, either from the assistant (Cobalt) or the user.
#[derive(Clone, PartialEq)]
pub enum ChatRole {
    Assistant,
    User,
}

/// A single message plus, for assistant messages, an optional options
/// widget shown directly under the bubble (as in c1).
#[derive(Clone, PartialEq)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub text: String,
    pub options: Vec<String>,
}

impl ChatMessage {
    pub fn assistant(text: &str) -> Self {
        Self {
            role: ChatRole::Assistant,
            text: text.to_string(),
            options: Vec::new(),
        }
    }

    pub fn assistant_with_options(text: &str, options: &[&str]) -> Self {
        Self {
            role: ChatRole::Assistant,
            text: text.to_string(),
            options: options.iter().map(|s| s.to_string()).collect(),
        }
    }

    pub fn user(text: &str) -> Self {
        Self {
            role: ChatRole::User,
            text: text.to_string(),
            options: Vec::new(),
        }
    }
}

/// Header, cloned from c1: hamburger in a dark circle at left, the Cobalt
/// avatar centered with the name in a pill below it, and a pill at right
/// holding the phone icon and three dots.
#[component]
pub fn ChatHeader(
    /// Agent display name shown in the pill under the avatar.
    #[prop(into)]
    agent_name: String,
    /// Placeholder text for the composer, which names the chat.
    #[prop(into)]
    chat_title: String,
    /// Fired when the hamburger is tapped. Frame only: ChatView opens
    /// the drawer; the drawer items' actions are function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_menu: Callback<()>,
    /// Fired when the phone icon is tapped. Frame only: ChatView opens
    /// the call dialog; the call itself is function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_call: Callback<()>,
    /// Fired when the three-dots icon is tapped. Frame only: ChatView
    /// opens the options menu; the menu items are function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_more: Callback<()>,
) -> impl IntoView {
    let _ = chat_title;
    view! {
        <header class="mews-chat-header">
            <button
                class="mews-header-pill menu"
                aria-label="Open menu"
                on:click=move |_| on_menu.run(())
            >
                <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                    <line x1="4" y1="7" x2="20" y2="7" />
                    <line x1="4" y1="12" x2="20" y2="12" />
                    <line x1="4" y1="17" x2="20" y2="17" />
                </svg>
            </button>
            <div class="mews-header-avatar">
                <div class="mews-avatar" role="img" aria-label="Cobalt avatar">
                    <svg width="44" height="44" viewBox="0 0 48 48" fill="none">
                        <circle cx="24" cy="22" r="14" fill="#f5f5f7" />
                        <ellipse cx="24" cy="22" rx="9" ry="7" fill="#0b0b0d" />
                        <path d="M14 34 Q24 28 34 34 L32 44 L16 44 Z" fill="#f5f5f7" />
                        <rect x="21" y="38" width="6" height="4" rx="1" fill="#7c3aed" />
                    </svg>
                </div>
                <span class="mews-avatar-name">{agent_name}</span>
            </div>
            <div class="mews-header-pill actions">
                <button
                    class="mews-composer-icon"
                    aria-label="Start a voice call"
                    on:click=move |_| on_call.run(())
                >
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72c.127.96.361 1.903.7 2.81a2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45c.907.339 1.85.573 2.81.7A2 2 0 0 1 22 16.92z" />
                    </svg>
                </button>
                <button
                    class="mews-composer-icon"
                    aria-label="More options"
                    on:click=move |_| on_more.run(())
                >
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor">
                        <circle cx="5" cy="12" r="1.8" />
                        <circle cx="12" cy="12" r="1.8" />
                        <circle cx="19" cy="12" r="1.8" />
                    </svg>
                </button>
            </div>
        </header>
    }
}

/// Press-and-hold (~800ms) handlers for a message bubble: pressing down
/// arms a timer, releasing or sliding off cancels it, and the timer
/// firing reports the long press (F45 frame behavior).
fn long_press_handlers(
    on_long_press: Callback<()>,
) -> (
    impl FnMut(leptos::ev::PointerEvent) + Clone,
    impl FnMut(leptos::ev::PointerEvent) + Clone,
) {
    let timer = RwSignal::new(None::<TimeoutHandle>);
    let start_press = move |_| {
        if let Ok(handle) = set_timeout_with_handle(
            move || on_long_press.run(()),
            Duration::from_millis(800),
        ) {
            timer.set(Some(handle));
        }
    };
    let cancel_press = move |_| {
        if let Some(handle) = timer.get_untracked() {
            handle.clear();
            timer.set(None);
        }
    };
    (start_press, cancel_press)
}

/// Assistant message: dark grey rounded bubble, white text, large radius.
#[component]
pub fn AssistantBubble(
    #[prop(into)] text: String,
    /// Fired after a ~800ms press-and-hold on the bubble. Frame only:
    /// ChatView opens the message actions menu; the actions inside it
    /// are function phase and stay inert.
    #[prop(default = Callback::new(|_| ()))]
    on_long_press: Callback<()>,
) -> impl IntoView {
    let (start_press, cancel_press) = long_press_handlers(on_long_press);
    view! {
        <div
            class="mews-bubble-assistant"
            on:pointerdown=start_press
            on:pointerup=cancel_press.clone()
            on:pointerleave=cancel_press.clone()
            on:pointercancel=cancel_press
        >
            {text}
        </div>
    }
}

/// The user's own message. Not visible in c1; same dark theme, right
/// aligned, so the ownership difference stays visible.
#[component]
pub fn UserBubble(
    #[prop(into)] text: String,
    /// Fired after a ~800ms press-and-hold on the bubble. Frame only:
    /// ChatView opens the message actions menu; the actions inside it
    /// are function phase and stay inert.
    #[prop(default = Callback::new(|_| ()))]
    on_long_press: Callback<()>,
) -> impl IntoView {
    let (start_press, cancel_press) = long_press_handlers(on_long_press);
    view! {
        <div
            class="mews-bubble-user"
            on:pointerdown=start_press
            on:pointerup=cancel_press.clone()
            on:pointerleave=cancel_press.clone()
            on:pointercancel=cancel_press
        >
            {text}
        </div>
    }
}

/// Options widget: dashed rounded rectangle buttons, white text, stacked
/// under the assistant message that offered them.
#[component]
pub fn OptionsWidget(
    options: Vec<String>,
    /// Fired with the chip text when a suggestion chip is tapped. Frame
    /// behavior (F45): ChatView fills the composer with the chip text.
    #[prop(default = Callback::new(|_| ()))]
    on_select: Callback<String>,
) -> impl IntoView {
    view! {
        <div class="mews-options">
            <For
                each=move || options.clone()
                key=|option| option.clone()
                children=move |option: String| {
                    let label = option.clone();
                    view! {
                        <button
                            class="mews-option"
                            on:click=move |_| on_select.run(option.clone())
                        >
                            {label}
                        </button>
                    }
                }
            />
        </div>
    }
}

/// Composer: dark pill with a plus icon at left and a microphone at right.
/// The placeholder names the agent and is short enough to fit the
/// composer ("Message Cobalt", F17).
#[component]
pub fn Composer(
    /// Placeholder text, for example "Message Cobalt".
    #[prop(into)]
    placeholder: String,
    /// The composer text, owned by the caller so suggestion chips can
    /// fill it (F45 frame behavior).
    draft: RwSignal<String>,
    /// Fired when the + button is tapped. Frame only: ChatView opens the
    /// attachment picker; picking an attachment is function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_attach: Callback<()>,
    /// Fired when the mic button is tapped. Frame only: ChatView opens
    /// the dictate dialog; dictation itself is function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_dictate: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="mews-composer-wrap">
            <div class="mews-composer">
                <button
                    class="mews-composer-icon"
                    aria-label="Add attachment"
                    on:click=move |_| on_attach.run(())
                >
                    <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                        <line x1="12" y1="5" x2="12" y2="19" />
                        <line x1="5" y1="12" x2="19" y2="12" />
                    </svg>
                </button>
                <input
                    type="text"
                    placeholder=placeholder
                    prop:value=move || draft.get()
                    on:input=move |ev| draft.set(event_target_value(&ev))
                />
                <button
                    class="mews-composer-icon"
                    aria-label="Dictate"
                    on:click=move |_| on_dictate.run(())
                >
                    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <rect x="9" y="2" width="6" height="12" rx="3" />
                        <path d="M5 10a7 7 0 0 0 14 0" />
                        <line x1="12" y1="17" x2="12" y2="22" />
                    </svg>
                </button>
            </div>
        </div>
    }
}

/// The full chat screen: header, message list, composer.
/// Demo content is the verbatim text visible in capture c1.
///
/// Frame overlays (fix pass 6, F43/F44/F45): the hamburger opens a
/// drawer, "⋯" opens an options menu, the phone opens a call dialog,
/// + opens an attachment picker, the mic opens a dictate dialog,
/// tapping a suggestion chip fills the composer with the chip text,
/// and a ~800ms press-and-hold on a message bubble opens the message
/// actions menu. Every overlay closes on its backdrop, on picking an
/// item, on its Close button, and on Escape. The actions inside the
/// overlays that need backend data are function phase and stay inert.
#[component]
pub fn ChatView() -> impl IntoView {
    let messages = vec![
        ChatMessage::assistant(
            "I see. So the audit doc is the source of truth, the UI inventory is the shape of every surface, and the plan is to get the shape of all apps, buttons, and functions as close to the T as possible, as close an approximation of what Mews2 currently looks like as can be done. Phase 1 is a clone, the clean rebuild is Phase 3 only.",
        ),
        ChatMessage::assistant_with_options(
            "One honest gap: the docs do not give exact pixel shape, button size, color, spacing, or type. I did not invent those. That part needs your phone. Screenshots of each iOS screen, in order, Chat, Feed, Ideas, Goals, Library, side panel, Settings, status screen, long-press menu, approval card, and a chat with an artifact and a document, and I will update the inventory from those, never from memory.\n\nWant to start that capture now, or hold it for later?",
            &[
                "I'll send screenshots of the iOS app now",
                "Hold the UI capture for later",
            ],
        ),
    ];

    let draft = RwSignal::new(String::new());
    let drawer_open = RwSignal::new(false);
    let more_open = RwSignal::new(false);
    let call_open = RwSignal::new(false);
    let attach_open = RwSignal::new(false);
    let dictate_open = RwSignal::new(false);
    let msg_menu = RwSignal::new(None::<String>);

    // Escape closes whichever overlay is open.
    let close_overlays = move || {
        drawer_open.set(false);
        more_open.set(false);
        call_open.set(false);
        attach_open.set(false);
        dictate_open.set(false);
        msg_menu.set(None);
    };
    let esc_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            close_overlays();
        }
    });
    on_cleanup(move || esc_handle.remove());

    view! {
        <div class="mews-chat">
            <ChatHeader
                agent_name="Cobalt"
                chat_title="Create master plan documentation"
                on_menu=Callback::new(move |_| drawer_open.set(true))
                on_call=Callback::new(move |_| call_open.set(true))
                on_more=Callback::new(move |_| more_open.set(true))
            />
            <div class="mews-messages">
                <For
                    each=move || messages.clone()
                    key=|message| message.text.clone()
                    children=move |message: ChatMessage| {
                        let long_press_target = message.text.clone();
                        match message.role {
                            ChatRole::Assistant => view! {
                                <>
                                    <AssistantBubble
                                        text=message.text.clone()
                                        on_long_press=Callback::new(move |_| {
                                            msg_menu.set(Some(long_press_target.clone()))
                                        })
                                    />
                                    {(!message.options.is_empty()).then(|| view! {
                                        <OptionsWidget
                                            options=message.options.clone()
                                            on_select=Callback::new(move |option: String| {
                                                draft.set(option)
                                            })
                                        />
                                    })}
                                </>
                            }
                            .into_any(),
                            ChatRole::User => view! {
                                <UserBubble
                                    text=message.text.clone()
                                    on_long_press=Callback::new(move |_| {
                                        msg_menu.set(Some(long_press_target.clone()))
                                    })
                                />
                            }
                            .into_any(),
                        }
                    }
                />
            </div>
            <Composer
                placeholder="Message Cobalt"
                draft=draft
                on_attach=Callback::new(move |_| attach_open.set(true))
                on_dictate=Callback::new(move |_| dictate_open.set(true))
            />
            <Show when=move || drawer_open.get()>
                <div
                    class="mews-overlay-backdrop"
                    on:click=move |_| drawer_open.set(false)
                />
                <aside class="mews-drawer" role="dialog" aria-label="Menu">
                    <div class="mews-drawer-head">
                        <span class="mews-drawer-title">"Menu"</span>
                        <button
                            type="button"
                            class="mews-drawer-close"
                            aria-label="Close menu"
                            on:click=move |_| drawer_open.set(false)
                        >
                            "✕"
                        </button>
                    </div>
                    <button
                        type="button"
                        class="mews-drawer-item"
                        on:click=move |_| drawer_open.set(false)
                    >
                        "New chat"
                    </button>
                    <button
                        type="button"
                        class="mews-drawer-item"
                        on:click=move |_| drawer_open.set(false)
                    >
                        "Search chats"
                    </button>
                    <button
                        type="button"
                        class="mews-drawer-item"
                        on:click=move |_| drawer_open.set(false)
                    >
                        "Status"
                    </button>
                    <button
                        type="button"
                        class="mews-drawer-item"
                        on:click=move |_| drawer_open.set(false)
                    >
                        "Settings"
                    </button>
                </aside>
            </Show>
            <Show when=move || more_open.get()>
                <div
                    class="mews-overlay-backdrop"
                    on:click=move |_| more_open.set(false)
                />
                <div class="mews-more-menu" role="menu" aria-label="More options">
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| more_open.set(false)
                    >
                        "Rename chat"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| more_open.set(false)
                    >
                        "Share chat"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| more_open.set(false)
                    >
                        "Delete chat"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| more_open.set(false)
                    >
                        "Close"
                    </button>
                </div>
            </Show>
            <Show when=move || call_open.get()>
                <div
                    class="mews-overlay-backdrop"
                    on:click=move |_| call_open.set(false)
                />
                <div class="mews-dialog" role="dialog" aria-label="Voice call">
                    <h2 class="mews-dialog-title">"Voice call"</h2>
                    <p class="mews-dialog-body">"Voice call with Cobalt"</p>
                    <button
                        type="button"
                        class="mews-dialog-close"
                        on:click=move |_| call_open.set(false)
                    >
                        "Close"
                    </button>
                </div>
            </Show>
            <Show when=move || attach_open.get()>
                <div
                    class="mews-overlay-backdrop"
                    on:click=move |_| attach_open.set(false)
                />
                <div class="mews-dialog" role="dialog" aria-label="Add attachment">
                    <h2 class="mews-dialog-title">"Add attachment"</h2>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| attach_open.set(false)
                    >
                        "Photo or video"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| attach_open.set(false)
                    >
                        "Document"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| attach_open.set(false)
                    >
                        "Take a photo"
                    </button>
                    <button
                        type="button"
                        class="mews-dialog-close"
                        on:click=move |_| attach_open.set(false)
                    >
                        "Close"
                    </button>
                </div>
            </Show>
            <Show when=move || dictate_open.get()>
                <div
                    class="mews-overlay-backdrop"
                    on:click=move |_| dictate_open.set(false)
                />
                <div class="mews-dialog" role="dialog" aria-label="Dictate">
                    <h2 class="mews-dialog-title">"Dictate"</h2>
                    <div class="mews-dialog-mic" aria-hidden="true">
                        <svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                            <rect x="9" y="2" width="6" height="12" rx="3" />
                            <path d="M5 10a7 7 0 0 0 14 0" />
                            <line x1="12" y1="17" x2="12" y2="22" />
                        </svg>
                    </div>
                    <button
                        type="button"
                        class="mews-dialog-close"
                        on:click=move |_| dictate_open.set(false)
                    >
                        "Close"
                    </button>
                </div>
            </Show>
            <Show when=move || msg_menu.get().is_some()>
                <div
                    class="mews-overlay-backdrop"
                    on:click=move |_| msg_menu.set(None)
                />
                <div class="mews-dialog" role="menu" aria-label="Message actions">
                    <h2 class="mews-dialog-title">"Message actions"</h2>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| msg_menu.set(None)
                    >
                        "Copy"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| msg_menu.set(None)
                    >
                        "React"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| msg_menu.set(None)
                    >
                        "Reply"
                    </button>
                    <button
                        type="button"
                        class="mews-dialog-close"
                        on:click=move |_| msg_menu.set(None)
                    >
                        "Close"
                    </button>
                </div>
            </Show>
        </div>
    }
}
