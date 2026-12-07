//! Mews2 chat UI and composer, cloned from Muse iOS capture c1
//! (MASTER.xml `ui_capture`, Muse v18.3.0, iPhone 17 Pro).
//!
//! Components in this crate:
//! - `ChatHeader`: hamburger in a dark circle left, the two-orchestrator
//!   avatar pair (NEMOUNON and UNINIX, fix pass 10, d23) centered, phone
//!   icon plus three dots in a pill at right. The header floats over the
//!   message list (fix pass 13, #24); the "Needs approval" link sits
//!   under the avatar pair while a request is pending (c47, #6).
//! - `AssistantBubble`: dark grey rounded bubble, white text, with the
//!   suggestion chips inside it sharing its background (fix pass 13, #9).
//! - `UserBubble`: the user's own message, purple/lavender-tinted and
//!   right aligned (fix pass 13, #8; tint sampled from c48).
//! - `OptionsWidget`: dashed rounded rectangle buttons, white text.
//! - `Composer`: growing textarea (fix pass 13, #23), placeholder names
//!   the chat (fix pass 13, #22), plus icon left, microphone right, blue
//!   send button that appears while typing (fix pass 12).
//! - `ChatView`: header + message list + composer, the full chat screen.
//!   Owns the approval card in the message flow (#6), the floating
//!   long-press menu with reaction tray (#5), reply threading (#51/#52),
//!   the typing indicator and empty state (#53), and hold feedback with
//!   near-bottom-only auto-scroll (#58).
//!
//! The demo messages in `ChatView` are the verbatim text visible in c1.
//! Exact pixel values are not in the source docs; sizes here are the
//! closest approximation from the capture (see style.css).
//!
//! Fix pass 13 (Dec 6, 2026) frame rules that bind this crate:
//! - Every control produces visible frame feedback on tap (state change,
//!   navigation, dialog, toggle, text change). Where the real effect
//!   needs the backend, the frame feedback is honest and local and the
//!   backend call is a clearly-marked function-phase stub: never a
//!   silent no-op, never a fake success.
//! - No composer emoji picker is invented (no capture shows one).
//! - Reply threading (#51/#52) is a FILLED SLOT (d27, MASTER.xml
//!   `message_visuals`): no capture shows a quoted reply UI, so the
//!   quoted block above the message inside the same bubble and the
//!   composer reply indicator are a best determination pending Freddy's
//!   ruling, never a clone claim.

use leptos::leptos_dom::helpers::{
    set_timeout_with_handle, window, window_event_listener, TimeoutHandle,
};
use leptos::prelude::*;
use leptos::ev;
use mews2_approval_card::{
    ApprovalCard, ApprovalDecision, ApprovalDetail, ApprovalRequest, NeedsApprovalLink,
};
use mews2_shared::{DuoAvatar, DuoAvatarSize};
use std::time::Duration;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
#[cfg(feature = "standalone-demo")]
use wasm_bindgen::prelude::*;

/// Mount the chat screen. Entry point for the standalone Trunk CSR demo only.
/// Gated behind `standalone-demo`: the assembled app in ui/app owns the
/// single start function, and a second start export breaks wasm-bindgen.
#[cfg(feature = "standalone-demo")]
#[wasm_bindgen(start)]
pub fn start() {
    mount_to_body(|| view! { <ChatView /> });
}

/// One chat message, either from the assistant (Cobalt) or the user.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum ChatRole {
    #[default]
    Assistant,
    User,
}

/// What a message replies to: the replied-to message's id plus the
/// quoted text.
///
/// FILLED SLOT (d27, MASTER.xml `message_visuals`): no capture shows a
/// quoted reply UI. The quoted text renders as a smaller block above the
/// message inside the same bubble, and the composer shows a reply
/// indicator naming the message being replied to while the draft is open.
/// Best determination, pending Freddy's ruling after the push, never a
/// clone claim.
#[derive(Clone, PartialEq, Debug)]
pub struct ReplyRef {
    pub id: u64,
    pub text: String,
}

/// A single message plus, for assistant messages, an optional options
/// widget shown inside the bubble (as in c1, fix pass 13 #9). `id` is a
/// local stable key for the message list (fix pass 12): message text
/// alone is not unique, a user can send the same text twice.
/// `reply_to` carries the quote for #51/#52; `reaction` is the local
/// selected reaction from the long-press tray (#5); `has_sources` /
/// `has_photo` gate the conditional "View sources" / "Save to Photos"
/// menu rows (#5). None of the demo messages carries sources or a photo,
/// so those rows do not render until a message that does exists.
#[derive(Clone, PartialEq)]
pub struct ChatMessage {
    pub id: u64,
    pub role: ChatRole,
    pub text: String,
    pub options: Vec<String>,
    pub reply_to: Option<ReplyRef>,
    pub reaction: Option<String>,
    pub has_sources: bool,
    pub has_photo: bool,
}

impl ChatMessage {
    pub fn assistant(text: &str) -> Self {
        Self {
            id: 0,
            role: ChatRole::Assistant,
            text: text.to_string(),
            options: Vec::new(),
            reply_to: None,
            reaction: None,
            has_sources: false,
            has_photo: false,
        }
    }

    pub fn assistant_with_options(text: &str, options: &[&str]) -> Self {
        Self {
            id: 0,
            role: ChatRole::Assistant,
            text: text.to_string(),
            options: options.iter().map(|s| s.to_string()).collect(),
            reply_to: None,
            reaction: None,
            has_sources: false,
            has_photo: false,
        }
    }

    pub fn user(text: &str) -> Self {
        Self {
            id: 0,
            role: ChatRole::User,
            text: text.to_string(),
            options: Vec::new(),
            reply_to: None,
            reaction: None,
            has_sources: false,
            has_photo: false,
        }
    }
}

/// What the long-press menu acts on: the message id and role, not just
/// its text (fix pass 13, #5). The old `msg_menu` stored text only, so
/// the menu could not tell an own message from an assistant one.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct MsgMenuTarget {
    pub id: u64,
    pub role: ChatRole,
    pub text: String,
    pub has_sources: bool,
    pub has_photo: bool,
}

/// Short snippet of a message, for the composer reply indicator (#51).
fn snippet(text: &str) -> String {
    const MAX: usize = 48;
    let mut out: String = text.chars().take(MAX).collect();
    if text.chars().count() > MAX {
        out.push('…');
    }
    out
}

/// Header, cloned from c1: hamburger in a dark circle at left, the
/// two-orchestrator avatar pair centered (NEMOUNON first, UNINIX second,
/// fix pass 10, d23; the pair replaces the single Cobalt avatar and its
/// name pill), and a pill at right holding the phone icon and three dots.
///
/// Fix pass 13: the header floats over the message list (#24, CSS), the
/// "Needs approval" link renders under the avatar pair while a request
/// is pending (#6, c47), and `chat_title` is no longer discarded (#22):
/// it names the chat for the composer's placeholder and for this
/// header's accessible label.
#[component]
pub fn ChatHeader(
    /// The chat's title, e.g. "Create master plan documentation".
    /// Passed as a signal so a rename (#10) updates the composer
    /// placeholder and this label with it.
    #[prop(default = RwSignal::new("Cobalt".to_string()))]
    chat_title: RwSignal<String>,
    /// Fired when the hamburger is tapped. Frame only: ChatView opens
    /// the drawer; the drawer items navigate through
    /// `ChatView::on_drawer_navigate` (#3).
    #[prop(default = Callback::new(|_| ()))]
    on_menu: Callback<()>,
    /// Fired when the phone icon is tapped. Frame only: ChatView opens
    /// the call dialog; the call itself is function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_call: Callback<()>,
    /// Fired when the three-dots icon is tapped. Frame only: ChatView
    /// opens the options menu; the menu items are frame-local (#10).
    #[prop(default = Callback::new(|_| ()))]
    on_more: Callback<()>,
    /// True while an approval request is pending. Passed as a signal so
    /// the link appears and disappears with the card (#6).
    #[prop(default = RwSignal::new(false))]
    approval_pending: RwSignal<bool>,
    /// Fired when the "Needs approval" link is tapped. ChatView scrolls
    /// the message list to the card internally (#6).
    #[prop(default = Callback::new(|_| ()))]
    on_approval_link: Callback<()>,
    /// Fired when the avatar pair is tapped. Fix pass 13 (#1): the
    /// pair is the real trigger for the Status screen, replacing the
    /// removed Assembly bar. The default is a no-op.
    #[prop(default = Callback::new(|_| ()))]
    on_avatar_tap: Callback<()>,
) -> impl IntoView {
    view! {
        <header
            class="mews-chat-header"
            aria-label=move || format!("Chat: {}", chat_title.get())
        >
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
                <button
                    type="button"
                    class="mews-header-avatar-btn"
                    aria-label="View status"
                    on:click=move |_| on_avatar_tap.run(())
                >
                    <DuoAvatar size=DuoAvatarSize::Small />
                </button>
                <Show when=move || approval_pending.get()>
                    <NeedsApprovalLink
                        on_click=Callback::new(move |_| on_approval_link.run(()))
                    />
                </Show>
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

/// Press-and-hold (~800ms) handlers for a message bubble, with hold
/// feedback and swipe-to-reply (fix pass 13, #58, #52).
///
/// Pressing down arms the timer and marks the bubble pressed (the
/// `mews-bubble-pressed` class); releasing or sliding off cancels it
/// and clears the mark. If the timer fires, the long-press menu opens.
/// A quick horizontal swipe (at least 60px, mostly horizontal, released
/// before the timer fires) starts a reply instead. The swipe direction
/// is not specified by any capture; either direction works.
fn press_handlers(
    pressed: RwSignal<bool>,
    on_long_press: Callback<()>,
    on_swipe_reply: Callback<()>,
) -> (
    impl FnMut(leptos::ev::PointerEvent) + Clone,
    impl FnMut(leptos::ev::PointerEvent) + Clone,
    impl FnMut(leptos::ev::PointerEvent) + Clone,
) {
    let timer = RwSignal::new(None::<TimeoutHandle>);
    let fired = RwSignal::new(false);
    let start_x = RwSignal::new(0i32);
    let start_y = RwSignal::new(0i32);
    let start_press = move |ev: leptos::ev::PointerEvent| {
        pressed.set(true);
        fired.set(false);
        start_x.set(ev.client_x());
        start_y.set(ev.client_y());
        if let Ok(handle) = set_timeout_with_handle(
            move || {
                pressed.set(false);
                fired.set(true);
                on_long_press.run(());
            },
            Duration::from_millis(800),
        ) {
            timer.set(Some(handle));
        }
    };
    let end_press = move |ev: leptos::ev::PointerEvent| {
        if let Some(handle) = timer.get_untracked() {
            handle.clear();
            timer.set(None);
        }
        let was_pressed = pressed.get_untracked();
        pressed.set(false);
        if was_pressed && !fired.get_untracked() {
            let dx = ev.client_x() - start_x.get_untracked();
            let dy = ev.client_y() - start_y.get_untracked();
            if dx.abs() >= 60 && dy.abs() <= 50 {
                on_swipe_reply.run(());
            }
        }
    };
    let cancel_press = move |_| {
        if let Some(handle) = timer.get_untracked() {
            handle.clear();
            timer.set(None);
        }
        pressed.set(false);
    };
    (start_press, end_press, cancel_press)
}

/// The quoted reply block above a message, inside the same bubble
/// (FILLED SLOT, #51/#52, d27). Smaller muted text, capped at two
/// lines by CSS.
fn quote_block(reply_to: Option<ReplyRef>) -> impl IntoView {
    reply_to.map(|r| {
        view! { <div class="mews-quote">{r.text}</div> }
    })
}

/// Assistant message: dark grey rounded bubble, white text, large radius.
/// The suggestion chips render INSIDE the bubble, sharing its background
/// (fix pass 13, #9, c1), never as siblings after it.
#[component]
pub fn AssistantBubble(
    #[prop(into)] text: String,
    /// Suggestion chips for this message; rendered inside the bubble.
    #[prop(default = Vec::new())]
    options: Vec<String>,
    /// Quoted reply for this message, if it replies to one (#51).
    #[prop(default = None)]
    reply_to: Option<ReplyRef>,
    /// Fired after a ~800ms press-and-hold on the bubble. Frame only:
    /// ChatView opens the floating message menu (#5).
    #[prop(default = Callback::new(|_| ()))]
    on_long_press: Callback<()>,
    /// Fired on a quick horizontal swipe on the bubble. Frame only:
    /// ChatView starts a reply to this message (#52).
    #[prop(default = Callback::new(|_| ()))]
    on_swipe_reply: Callback<()>,
    /// Fired with the chip text when a suggestion chip is tapped. Frame
    /// behavior: ChatView fills the composer and focuses it (#25).
    #[prop(default = Callback::new(|_| ()))]
    on_select: Callback<String>,
) -> impl IntoView {
    let pressed = RwSignal::new(false);
    let (start_press, end_press, cancel_press) =
        press_handlers(pressed, on_long_press, on_swipe_reply);
    view! {
        <div
            class="mews-bubble-assistant"
            class:mews-bubble-pressed=move || pressed.get()
            on:pointerdown=start_press
            on:pointerup=end_press.clone()
            on:pointerleave=cancel_press.clone()
            on:pointercancel=cancel_press
        >
            {quote_block(reply_to)}
            {text}
            {(!options.is_empty()).then(|| view! {
                <OptionsWidget
                    options=options.clone()
                    on_select=on_select
                />
            })}
        </div>
    }
}

/// The user's own message. Purple/lavender-tinted, right aligned,
/// max-width 85% (fix pass 13, #8, c47/c48/c49). The tint
/// `--mews-user-bubble: #34304a` was sampled from the user bubble in
/// c48: the raw sample was #1a1825, but the capture is dimmed by the
/// long-press overlay, and the assistant bubble in the same frame
/// samples at #0e0e0e against its known #1c1c1e, a 0.5 dimming factor,
/// so the undimmed tint is (26, 24, 37) / 0.5 = (52, 48, 74) = #34304a.
/// A desaturated dark lavender, blue channel clearly above red/green.
#[component]
pub fn UserBubble(
    #[prop(into)] text: String,
    /// Quoted reply for this message, if it replies to one (#51).
    #[prop(default = None)]
    reply_to: Option<ReplyRef>,
    /// Fired after a ~800ms press-and-hold on the bubble. Frame only:
    /// ChatView opens the floating message menu (#5).
    #[prop(default = Callback::new(|_| ()))]
    on_long_press: Callback<()>,
    /// Fired on a quick horizontal swipe on the bubble. Frame only:
    /// ChatView starts a reply to this message (#52).
    #[prop(default = Callback::new(|_| ()))]
    on_swipe_reply: Callback<()>,
) -> impl IntoView {
    let pressed = RwSignal::new(false);
    let (start_press, end_press, cancel_press) =
        press_handlers(pressed, on_long_press, on_swipe_reply);
    view! {
        <div
            class="mews-bubble-user"
            class:mews-bubble-pressed=move || pressed.get()
            on:pointerdown=start_press
            on:pointerup=end_press.clone()
            on:pointerleave=cancel_press.clone()
            on:pointercancel=cancel_press
        >
            {quote_block(reply_to)}
            {text}
        </div>
    }
}

/// Options widget: dashed rounded rectangle buttons, white text, stacked
/// inside the assistant bubble that offered them (#9).
#[component]
pub fn OptionsWidget(
    options: Vec<String>,
    /// Fired with the chip text when a suggestion chip is tapped. Frame
    /// behavior (F45, #25): ChatView fills the composer with the chip
    /// text and focuses the input so the keyboard appears.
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
/// While the composer holds text the microphone scoots left and a blue
/// send button appears at the far right (fix pass 12, Freddy's word);
/// with the composer empty there is no send button.
///
/// Fix pass 13:
/// - #23: the field is a growing textarea, not a single-line input.
///   Enter sends, Shift+Enter inserts a newline (standard behavior, not
///   a clone claim: no capture shows a multi-line composer). It grows to
///   120px, then scrolls.
/// - #22: the placeholder names the chat: "Message in {chat_title}",
///   truncated by CSS ellipsis as in c1.
/// - #51: while a reply draft is open, a reply indicator above the
///   composer names the message being replied to; cancelling the
///   indicator cancels the reply.
#[component]
pub fn Composer(
    /// The chat's title, used for the placeholder. Passed as a signal
    /// so a rename (#10) updates the placeholder with it.
    #[prop(default = RwSignal::new("Cobalt".to_string()))]
    chat_title: RwSignal<String>,
    /// The composer text, owned by the caller so suggestion chips can
    /// fill it (F45 frame behavior, #25).
    draft: RwSignal<String>,
    /// The textarea node, owned by the caller so a chip tap can fill
    /// the composer AND focus the input (#25).
    #[prop(default = NodeRef::new())]
    input_ref: NodeRef<leptos::html::Textarea>,
    /// The message being replied to, if a reply draft is open (#51).
    #[prop(default = RwSignal::new(None))]
    reply_to: RwSignal<Option<ReplyRef>>,
    /// Fired when the reply indicator's cancel button is tapped (#51).
    #[prop(default = Callback::new(|_| ()))]
    on_cancel_reply: Callback<()>,
    /// Fired when the + button is tapped. Frame only: ChatView opens the
    /// attachment picker; picking an attachment is local, upload is
    /// function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_attach: Callback<()>,
    /// Fired when the mic button is tapped. Frame only: ChatView opens
    /// the dictate dialog; dictation itself is function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_dictate: Callback<()>,
    /// Fired with the draft text when the send button is tapped or
    /// Enter is pressed while the composer holds non-blank text.
    #[prop(default = Callback::new(|_| ()))]
    on_send: Callback<String>,
) -> impl IntoView {
    let has_text = move || !draft.get().trim().is_empty();
    // Grow the textarea to its content, capped at 120px; past that it
    // scrolls internally. Called on every input and after a send.
    let grow = move || {
        if let Some(el) = input_ref.get() {
            let _ = el.set_attribute("style", "height: auto;");
            let height = el.scroll_height().min(120);
            let _ = el.set_attribute("style", &format!("height: {height}px;"));
        }
    };
    let send = move || {
        let text = draft.get();
        if !text.trim().is_empty() {
            on_send.run(text);
        }
        if let Some(el) = input_ref.get() {
            let _ = el.set_attribute("style", "height: auto;");
        }
    };
    let send_on_click = send;
    let send_on_enter = send;
    let grow_on_input = grow;
    view! {
        <div class="mews-composer-wrap">
            <Show when=move || reply_to.get().is_some()>
                <div class="mews-reply-indicator">
                    <span>
                        {move || {
                            reply_to
                                .get()
                                .map(|r| format!("Replying to “{}”", snippet(&r.text)))
                                .unwrap_or_default()
                        }}
                    </span>
                    <button
                        type="button"
                        class="mews-reply-cancel"
                        aria-label="Cancel reply"
                        on:click=move |_| on_cancel_reply.run(())
                    >
                        "✕"
                    </button>
                </div>
            </Show>
            <div
                class="mews-composer"
                class:mews-composer--multiline=move || draft.get().contains('\n')
            >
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
                <textarea
                    rows="1"
                    placeholder=move || format!("Message in {}", chat_title.get())
                    prop:value=move || draft.get()
                    node_ref=input_ref
                    on:input=move |ev| {
                        draft.set(event_target_value(&ev));
                        grow_on_input();
                    }
                    on:keydown=move |ev| {
                        if ev.key() == "Enter" && !ev.shift_key() {
                            ev.prevent_default();
                            send_on_enter();
                        }
                    }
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
                <Show when=has_text>
                    <button
                        class="mews-composer-send"
                        aria-label="Send message"
                        on:click=move |_| send_on_click()
                    >
                        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
                            <line x1="12" y1="19" x2="12" y2="5" />
                            <polyline points="5 12 12 5 19 12" />
                        </svg>
                    </button>
                </Show>
            </div>
        </div>
    }
}

/// The reaction tray from c48: thumbs up, heart, laughing, surprised,
/// sad with tear, praying hands, fire, party popper, plus a "+" for more.
const REACTIONS: [&str; 8] = ["👍", "❤️", "😂", "😮", "😢", "🙏", "🔥", "🎉"];

/// The floating long-press menu (fix pass 13, #5, c48/c49): a reaction
/// tray above a menu, anchored near the message by the caller's
/// `.mews-msg-menu-anchor`, NOT a centered dialog. The backdrop is
/// transparent so the target message stays visible. Rows follow
/// c48/c49: assistant messages get Reply, Copy, Select, Share, and the
/// conditional "View sources" / "Save to Photos" rows; own messages get
/// Reply, Copy, Select, and Delete in red, with NO Share (c49). Every
/// row is wired to a callback; the caller decides the frame-local
/// effect (local state change) or the function-phase toast.
#[component]
pub fn MessageMenu(
    target: MsgMenuTarget,
    /// The reaction already on this message, if any, so the tray can
    /// mark it pressed.
    #[prop(default = None)]
    current_reaction: Option<String>,
    #[prop(default = Callback::new(|_| ()))]
    on_reply: Callback<()>,
    #[prop(default = Callback::new(|_| ()))]
    on_copy: Callback<()>,
    #[prop(default = Callback::new(|_| ()))]
    on_select: Callback<()>,
    #[prop(default = Callback::new(|_| ()))]
    on_share: Callback<()>,
    #[prop(default = Callback::new(|_| ()))]
    on_view_sources: Callback<()>,
    #[prop(default = Callback::new(|_| ()))]
    on_save_photos: Callback<()>,
    #[prop(default = Callback::new(|_| ()))]
    on_delete: Callback<()>,
    #[prop(default = Callback::new(|_| ()))]
    on_react: Callback<&'static str>,
    /// Fired when the tray's "+" is tapped. There is no fuller picker
    /// in any capture; the caller reports it as function phase.
    #[prop(default = Callback::new(|_| ()))]
    on_more_reactions: Callback<()>,
) -> impl IntoView {
    let is_user = target.role == ChatRole::User;
    let has_sources = target.has_sources;
    let has_photo = target.has_photo;
    // StoredValue (Copy) so the tray's per-emoji closure can read the
    // current reaction without moving this String out of the view.
    let current = StoredValue::new(current_reaction.clone());
    view! {
        <div class="mews-msg-menu-anchor">
            <div class="mews-reaction-tray" role="toolbar" aria-label="Reactions">
                <For
                    each=move || REACTIONS
                    key=|emoji| *emoji
                    children=move |emoji: &'static str| {
                        let is_current =
                            current.get_value().as_deref() == Some(emoji);
                        view! {
                            <button
                                type="button"
                                aria-label=format!("React {emoji}")
                                aria-pressed=if is_current { "true" } else { "false" }
                                on:click=move |_| on_react.run(emoji)
                            >
                                {emoji}
                            </button>
                        }
                    }
                />
                <button
                    type="button"
                    class="mews-reaction-more"
                    aria-label="More reactions"
                    on:click=move |_| on_more_reactions.run(())
                >
                    "+"
                </button>
            </div>
            <div class="mews-msg-menu" role="menu" aria-label="Message actions">
                <button
                    type="button"
                    class="mews-menu-item"
                    on:click=move |_| on_reply.run(())
                >
                    "Reply"
                </button>
                <button
                    type="button"
                    class="mews-menu-item"
                    on:click=move |_| on_copy.run(())
                >
                    "Copy"
                </button>
                <button
                    type="button"
                    class="mews-menu-item"
                    on:click=move |_| on_select.run(())
                >
                    "Select"
                </button>
                {(!is_user).then(|| view! {
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| on_share.run(())
                    >
                        "Share"
                    </button>
                })}
                {(!is_user && has_sources).then(|| view! {
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| on_view_sources.run(())
                    >
                        "View sources"
                    </button>
                })}
                {(!is_user && has_photo).then(|| view! {
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| on_save_photos.run(())
                    >
                        "Save to Photos"
                    </button>
                })}
                <button
                    type="button"
                    class="mews-menu-item"
                    class:mews-menu-item--danger=is_user
                    on:click=move |_| on_delete.run(())
                >
                    "Delete"
                </button>
            </div>
        </div>
    }
}

/// The full chat screen: header, message list, composer.
/// Demo content is the verbatim text visible in capture c1.
///
/// Frame overlays (fix pass 6, F43/F44/F45, extended fix pass 13): the
/// hamburger opens a drawer whose items navigate through
/// `on_drawer_navigate` (#3); "⋯" opens an options menu with a working
/// Rename dialog and Delete confirmation (#10); the phone opens a
/// richer in-call dialog shell (#11); + opens an attachment picker
/// with a real file input and a local preview chip (#12); the mic opens
/// a dictate dialog with a listening state (#13); tapping a suggestion
/// chip fills the composer and focuses it (#25); and a ~800ms
/// press-and-hold on a message bubble opens the floating message menu
/// with its reaction tray (#5). Every overlay closes on its backdrop,
/// on picking an item, on its Close button, and on Escape.
///
/// The approval card renders inside the message flow and its "Needs
/// approval" link inside the header pill under the avatar (#6, c47).
/// A decision is reported through `on_approval_decide` so the app can
/// record it in approvals history (fix pass 9 behavior); ChatView
/// removes the card after its ~250ms leave animation. The card itself
/// is the approval crate's component; ChatView only places it.
///
/// Backend-gated, frame-local here: sending (appends locally), the
/// call, upload, dictation, share, view-sources, save-to-photos, the
/// full reaction picker, and starting a genuinely new chat. Each one
/// either shows honest local frame feedback or says so in a toast;
/// none is a silent no-op and none fakes success.
#[component]
pub fn ChatView(
    /// Fired with "new-chat" | "search" | "status" | "settings" when a
    /// drawer item is tapped (#3). The app wires it to its real
    /// screens; the default is a no-op, so the old `<ChatView />` call
    /// site keeps compiling untouched.
    #[prop(default = Callback::new(|_| ()))]
    on_drawer_navigate: Callback<String>,
    /// Fired exactly once, with the user's decision, when they tap
    /// Allow or Deny on the in-flow approval card (#6). The app
    /// records the decision in approvals history (fix pass 9). The
    /// default is a no-op.
    #[prop(default = Callback::new(|_| ()))]
    on_approval_decide: Callback<ApprovalDecision>,
    /// Fired when the avatar pair in the header is tapped (#1). The
    /// app wires it to the Status screen. The default is a no-op.
    #[prop(default = Callback::new(|_| ()))]
    on_avatar_tap: Callback<()>,
) -> impl IntoView {
    // Demo content is the verbatim text visible in capture c1. The list
    // is a signal (fix pass 12) so a sent message appends to it at
    // frame level; ids are assigned here and at send time, never from
    // the text, so the same text twice still keys uniquely.
    let messages = RwSignal::new(vec![
        {
            let mut m = ChatMessage::assistant(
                "I see. So the audit doc is the source of truth, the UI inventory is the shape of every surface, and the plan is to get the shape of all apps, buttons, and functions as close to the T as possible, as close an approximation of what Mews2 currently looks like as can be done. Phase 1 is a clone, the clean rebuild is Phase 3 only.",
            );
            m.id = 0;
            m
        },
        {
            let mut m = ChatMessage::assistant_with_options(
                "One honest gap: the docs do not give exact pixel shape, button size, color, spacing, or type. I did not invent those. That part needs your phone. Screenshots of each iOS screen, in order, Chat, Feed, Ideas, Goals, Library, side panel, Settings, status screen, long-press menu, approval card, and a chat with an artifact and a document, and I will update the inventory from those, never from memory.\n\nWant to start that capture now, or hold it for later?",
                &[
                    "I'll send screenshots of the iOS app now",
                    "Hold the UI capture for later",
                ],
            );
            m.id = 1;
            m
        },
    ]);
    let next_id = RwSignal::new(2u64);

    let chat_title = RwSignal::new("Create master plan documentation".to_string());
    let draft = RwSignal::new(String::new());
    let reply_target = RwSignal::new(None::<ReplyRef>);
    let typing = RwSignal::new(false);
    let typing_seq = RwSignal::new(0u64);
    // History loading (#53): the chat history has no fetch yet, so the
    // skeleton rows show for a short beat on mount and then clear. This
    // is a frame placeholder until the history fetch lands, not a real
    // load; the rows use the shared ghost classes (d27).
    let history_loading = RwSignal::new(true);
    let _ = set_timeout_with_handle(
        move || history_loading.set(false),
        Duration::from_millis(600),
    );
    let toast = RwSignal::new(None::<String>);
    let toast_seq = RwSignal::new(0u64);
    let attachment = RwSignal::new(None::<String>);
    let selecting = RwSignal::new(None::<u64>);
    let drawer_open = RwSignal::new(false);
    let more_open = RwSignal::new(false);
    let call_open = RwSignal::new(false);
    let attach_open = RwSignal::new(false);
    let dictate_open = RwSignal::new(false);
    let rename_open = RwSignal::new(false);
    let rename_draft = RwSignal::new(String::new());
    let delete_confirm_open = RwSignal::new(false);
    let chat_deleted = RwSignal::new(false);
    let msg_menu = RwSignal::new(None::<MsgMenuTarget>);
    let approval_visible = RwSignal::new(true);

    let list_ref = NodeRef::<leptos::html::Div>::new();
    let composer_ref = NodeRef::<leptos::html::Textarea>::new();
    let approval_card_ref = NodeRef::<leptos::html::Div>::new();
    let photo_ref = NodeRef::<leptos::html::Input>::new();
    let doc_ref = NodeRef::<leptos::html::Input>::new();
    let camera_ref = NodeRef::<leptos::html::Input>::new();

    // Short-lived status line above the composer: the visible feedback
    // for actions whose real effect is function phase (share, upload,
    // view sources, save to photos, the full reaction picker).
    let show_toast = move |text: &str| {
        let text = text.to_string();
        toast.set(Some(text));
        let seq = toast_seq.get() + 1;
        toast_seq.set(seq);
        let _ = set_timeout_with_handle(
            move || {
                if toast_seq.get_untracked() == seq {
                    toast.set(None);
                }
            },
            Duration::from_millis(3000),
        );
    };

    // Escape closes whichever overlay is open.
    let close_overlays = move || {
        drawer_open.set(false);
        more_open.set(false);
        call_open.set(false);
        attach_open.set(false);
        dictate_open.set(false);
        rename_open.set(false);
        delete_confirm_open.set(false);
        msg_menu.set(None);
    };
    let esc_handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            close_overlays();
        }
    });
    on_cleanup(move || esc_handle.remove());

    // Typing indicator (#53): show it after Send, auto-clear after ~4s.
    // A frame placeholder until the LLM path lands; nothing here is a
    // real reply, and no fake assistant text is ever produced.
    let show_typing = move || {
        typing.set(true);
        let seq = typing_seq.get() + 1;
        typing_seq.set(seq);
        let _ = set_timeout_with_handle(
            move || {
                if typing_seq.get_untracked() == seq {
                    typing.set(false);
                }
            },
            Duration::from_millis(4000),
        );
    };

    // Sending (fix pass 12, extended #51): appends the draft as the
    // user's own message at frame level, carrying the reply quote when
    // a reply draft is open, and clears the composer and the reply
    // indicator. Sending to the backend is function phase, not done here.
    let send_message = move |text: String| {
        let text = text.trim().to_string();
        if text.is_empty() {
            return;
        }
        let id = next_id.get();
        next_id.set(id + 1);
        let mut message = ChatMessage::user(&text);
        message.id = id;
        message.reply_to = reply_target.get();
        messages.update(|list| list.push(message));
        reply_target.set(None);
        draft.set(String::new());
        show_typing();
    };

    // Auto-scroll (#58): scroll to the newest message ONLY when the
    // reader is already near the bottom (within 120px). A reader who
    // scrolled up is never yanked back down.
    Effect::new(move |_| {
        let _ = messages.get();
        let _ = typing.get();
        if let Some(el) = list_ref.get() {
            let near_bottom =
                el.scroll_height() - el.scroll_top() - el.client_height() < 120;
            if near_bottom {
                el.set_scroll_top(el.scroll_height());
            }
        }
    });

    // Local message edits from the long-press menu (#5).
    let set_reaction = move |id: u64, emoji: String| {
        messages.update(|list| {
            if let Some(m) = list.iter_mut().find(|m| m.id == id) {
                m.reaction = Some(emoji);
            }
        });
    };
    let delete_message = move |id: u64| {
        messages.update(|list| list.retain(|m| m.id != id));
    };
    let reaction_of = move |id: u64| {
        messages
            .get()
            .iter()
            .find(|m| m.id == id)
            .and_then(|m| m.reaction.clone())
    };

    // Long-press menu actions (#5). Reply and Delete change local
    // state; Copy writes the clipboard best-effort; Select marks the
    // message and shows the selection banner; Share, View sources,
    // Save to Photos, and the full reaction picker have no destination
    // yet, so they say so in a toast instead of silently doing nothing.
    let menu_reply = move |_| {
        if let Some(t) = msg_menu.get() {
            reply_target.set(Some(ReplyRef {
                id: t.id,
                text: t.text.clone(),
            }));
        }
        msg_menu.set(None);
        if let Some(el) = composer_ref.get() {
            let _ = el.focus();
        }
    };
    let menu_copy = move |_| {
        if let Some(t) = msg_menu.get() {
            // Best-effort clipboard write; the toast is the visible
            // feedback either way.
            let clipboard = window().navigator().clipboard();
            let _ = clipboard.write_text(&t.text);
            show_toast("Copied");
        }
        msg_menu.set(None);
    };
    let menu_select = move |_| {
        if let Some(t) = msg_menu.get() {
            selecting.set(Some(t.id));
        }
        msg_menu.set(None);
    };
    let menu_share = move |_| {
        show_toast("Sharing is function phase — no destination exists yet.");
        msg_menu.set(None);
    };
    let menu_view_sources = move |_| {
        show_toast("Sources view is function phase — no source list is wired yet.");
        msg_menu.set(None);
    };
    let menu_save_photos = move |_| {
        show_toast("Save to Photos is function phase — photo export is not wired yet.");
        msg_menu.set(None);
    };
    let menu_delete = move |_| {
        if let Some(t) = msg_menu.get() {
            delete_message(t.id);
        }
        msg_menu.set(None);
    };
    let menu_react = move |emoji: &'static str| {
        if let Some(t) = msg_menu.get() {
            set_reaction(t.id, emoji.to_string());
        }
        msg_menu.set(None);
    };
    let menu_more_reactions = move |_| {
        show_toast("Full reaction picker is function phase.");
        msg_menu.set(None);
    };

    // Attachment picking (#12): a real file input; the picked file's
    // name shows as a preview chip locally. Upload is backend-gated
    // (no HTTP client layer exists in the UI); nothing is sent.
    let on_file_picked = move |ev: ev::Event| {
        let name = ev
            .target()
            .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
            .and_then(|input| input.files())
            .and_then(|files| files.get(0))
            .map(|file| file.name());
        if let Some(name) = name {
            attachment.set(Some(name));
            attach_open.set(false);
            show_toast("Picked locally — upload is function phase, nothing was sent.");
        }
    };

    // The pending approval (c47) rendered in the message flow (#6).
    // Heading and body are the c47 request; the Space/Visibility rows
    // match the c47 detail box shape ("Private" is demo text). Held in
    // a StoredValue (Copy) so the per-message row closure can read it
    // without moving it out of the view.
    let approval_request = StoredValue::new(
        ApprovalRequest::new(
            "Allow Cobalt to share the space “Two Story House Framing Model”?",
            "This space may include personal information, information from your chats, and photos or videos you have shared.",
        )
        .with_details(vec![
            ApprovalDetail::new("Space", "Two Story House Framing Model"),
            ApprovalDetail::new("Visibility", "Private"),
        ]),
    );
    // Fix pass 9 behavior, preserved: the decision is reported to the
    // caller (the app records it in approvals history) and the card
    // animates out (~250ms) before ChatView removes it.
    let on_decide = Callback::new(move |decision: ApprovalDecision| {
        on_approval_decide.run(decision);
        let _ = set_timeout_with_handle(
            move || approval_visible.set(false),
            Duration::from_millis(300),
        );
    });

    // Drawer navigation (#3).
    let navigate = move |key: &'static str| {
        drawer_open.set(false);
        on_drawer_navigate.run(key.to_string());
    };

    view! {
        <div class="mews-chat">
            <ChatHeader
                chat_title=chat_title
                approval_pending=approval_visible
                on_menu=Callback::new(move |_| drawer_open.set(true))
                on_call=Callback::new(move |_| call_open.set(true))
                on_more=Callback::new(move |_| more_open.set(true))
                on_avatar_tap=on_avatar_tap
                on_approval_link=Callback::new(move |_| {
                    // Scroll the list to the card internally (#6).
                    if let Some(card) = approval_card_ref.get() {
                        card.scroll_into_view();
                    }
                })
            />
            <div class="mews-messages" node_ref=list_ref>
                <Show when=move || chat_deleted.get()>
                    <div class="mews-deleted-state">
                        <p class="mews-empty-state">"This chat was deleted."</p>
                        <button
                            type="button"
                            class="mews-dialog-close"
                            on:click=move |_| chat_deleted.set(false)
                        >
                            "Restore chat"
                        </button>
                    </div>
                </Show>
                <Show when=move || !chat_deleted.get()>
                    <Show when=move || history_loading.get()>
                        <div class="mews-skeleton" style="height: 64px;"></div>
                        <div class="mews-skeleton" style="height: 96px;"></div>
                    </Show>
                    <Show when=move || !history_loading.get()>
                        <For
                            each=move || messages.get()
                            key=|message| message.id
                            children=move |message: ChatMessage| {
                                let msg_id = message.id;
                                let is_user = message.role == ChatRole::User;
                                let msg_text = message.text.clone();
                                let msg_has_sources = message.has_sources;
                                let msg_has_photo = message.has_photo;
                                let approval_request_row = approval_request.get_value();
                                let msg_text_lp = msg_text.clone();
                                let msg_text_sr = msg_text.clone();
                                let long_press = Callback::new(move |_| {
                                    msg_menu.set(Some(MsgMenuTarget {
                                        id: msg_id,
                                        role: if is_user { ChatRole::User } else { ChatRole::Assistant },
                                        text: msg_text_lp.clone(),
                                        has_sources: msg_has_sources,
                                        has_photo: msg_has_photo,
                                    }));
                                });
                                let swipe_reply = Callback::new(move |_| {
                                    reply_target.set(Some(ReplyRef {
                                        id: msg_id,
                                        text: msg_text_sr.clone(),
                                    }));
                                    msg_menu.set(None);
                                    if let Some(el) = composer_ref.get() {
                                        let _ = el.focus();
                                    }
                                });
                                view! {
                                    <div
                                        class="mews-message-row"
                                        class:mews-message-row--user=is_user
                                        class:mews-message-selected=move || selecting.get() == Some(msg_id)
                                    >
                                        {if is_user {
                                            view! {
                                                <UserBubble
                                                    text=message.text.clone()
                                                    reply_to=message.reply_to.clone()
                                                    on_long_press=long_press
                                                    on_swipe_reply=swipe_reply
                                                />
                                            }
                                            .into_any()
                                        } else {
                                            view! {
                                                <AssistantBubble
                                                    text=message.text.clone()
                                                    options=message.options.clone()
                                                    reply_to=message.reply_to.clone()
                                                    on_long_press=long_press
                                                    on_swipe_reply=swipe_reply
                                                    on_select=Callback::new(move |option: String| {
                                                        draft.set(option);
                                                        if let Some(el) = composer_ref.get() {
                                                            let _ = el.focus();
                                                        }
                                                    })
                                                />
                                            }
                                            .into_any()
                                        }}
                                        <Show when=move || reaction_of(msg_id).is_some()>
                                            <div class="mews-reaction-row">
                                                <span class="mews-reaction-badge">
                                                    {move || reaction_of(msg_id).unwrap_or_default()}
                                                </span>
                                            </div>
                                        </Show>
                                        <Show when=move || approval_visible.get() && msg_id == 0>
                                            <div class="mews-approval-slot" node_ref=approval_card_ref>
                                                <ApprovalCard
                                                    request=approval_request_row.clone()
                                                    on_decide=on_decide
                                                />
                                            </div>
                                        </Show>
                                        <Show when=move || {
                                            msg_menu.get().as_ref().map(|t| t.id) == Some(msg_id)
                                        }>
                                            <MessageMenu
                                                target=msg_menu.get().unwrap_or_default()
                                                current_reaction=reaction_of(msg_id)
                                                on_reply=Callback::new(menu_reply)
                                                on_copy=Callback::new(menu_copy)
                                                on_select=Callback::new(menu_select)
                                                on_share=Callback::new(menu_share)
                                                on_view_sources=Callback::new(menu_view_sources)
                                                on_save_photos=Callback::new(menu_save_photos)
                                                on_delete=Callback::new(menu_delete)
                                                on_react=Callback::new(menu_react)
                                                on_more_reactions=Callback::new(menu_more_reactions)
                                            />
                                        </Show>
                                    </div>
                                }
                            }
                        />
                    </Show>
                    <Show when=move || typing.get()>
                        <div
                            class="mews-bubble-assistant mews-typing"
                            aria-label="Cobalt is typing"
                        >
                            <span class="mews-typing-dot" />
                            <span class="mews-typing-dot" />
                            <span class="mews-typing-dot" />
                        </div>
                    </Show>
                    <Show when=move || !history_loading.get() && messages.get().is_empty()>
                        <p class="mews-empty-state">
                            "No messages yet — send one below to start."
                        </p>
                    </Show>
                </Show>
            </div>
            <Show when=move || attachment.get().is_some()>
                <div class="mews-attachment-chip">
                    <span class="mews-attachment-name">
                        {move || attachment.get().unwrap_or_default()}
                    </span>
                    <span class="mews-attachment-note">"Not uploaded yet"</span>
                    <button
                        type="button"
                        class="mews-attachment-remove"
                        aria-label="Remove attachment"
                        on:click=move |_| attachment.set(None)
                    >
                        "✕"
                    </button>
                </div>
            </Show>
            <Show when=move || selecting.get().is_some()>
                <div class="mews-select-banner">
                    <span>"1 message selected"</span>
                    <span class="mews-select-note">
                        "Selection actions are function phase."
                    </span>
                    <button
                        type="button"
                        class="mews-select-done"
                        on:click=move |_| selecting.set(None)
                    >
                        "Done"
                    </button>
                </div>
            </Show>
            <Composer
                chat_title=chat_title
                draft=draft
                input_ref=composer_ref
                reply_to=reply_target
                on_cancel_reply=Callback::new(move |_| reply_target.set(None))
                on_attach=Callback::new(move |_| attach_open.set(true))
                on_dictate=Callback::new(move |_| dictate_open.set(true))
                on_send=Callback::new(move |text: String| send_message(text))
            />
            <input
                type="file"
                accept="image/*,video/*"
                class="mews-file-input"
                node_ref=photo_ref
                on:change=on_file_picked
            />
            <input
                type="file"
                class="mews-file-input"
                node_ref=doc_ref
                on:change=on_file_picked
            />
            <input
                type="file"
                accept="image/*"
                capture="environment"
                class="mews-file-input"
                node_ref=camera_ref
                on:change=on_file_picked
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
                        on:click=move |_| navigate("new-chat")
                    >
                        "New chat"
                    </button>
                    <button
                        type="button"
                        class="mews-drawer-item"
                        on:click=move |_| navigate("search")
                    >
                        "Search chats"
                    </button>
                    <button
                        type="button"
                        class="mews-drawer-item"
                        on:click=move |_| navigate("status")
                    >
                        "Status"
                    </button>
                    <button
                        type="button"
                        class="mews-drawer-item"
                        on:click=move |_| navigate("settings")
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
                        on:click=move |_| {
                            rename_draft.set(chat_title.get());
                            rename_open.set(true);
                            more_open.set(false);
                        }
                    >
                        "Rename chat"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| {
                            show_toast("Sharing is function phase — no destination exists yet.");
                            more_open.set(false);
                        }
                    >
                        "Share chat"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| {
                            delete_confirm_open.set(true);
                            more_open.set(false);
                        }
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
                    <div class="mews-call-avatars">
                        <DuoAvatar size=DuoAvatarSize::Medium />
                    </div>
                    <h2 class="mews-dialog-title">"Voice call"</h2>
                    <p class="mews-dialog-body">
                        "Calling Cobalt… The call itself is function phase: no live call is placed, and nothing is connected."
                    </p>
                    <button
                        type="button"
                        class="mews-danger-button"
                        on:click=move |_| call_open.set(false)
                    >
                        "End call"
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
                        on:click=move |_| {
                            attach_open.set(false);
                            if let Some(el) = photo_ref.get() {
                                el.click();
                            }
                        }
                    >
                        "Photo or video"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| {
                            attach_open.set(false);
                            if let Some(el) = doc_ref.get() {
                                el.click();
                            }
                        }
                    >
                        "Document"
                    </button>
                    <button
                        type="button"
                        class="mews-menu-item"
                        on:click=move |_| {
                            attach_open.set(false);
                            if let Some(el) = camera_ref.get() {
                                el.click();
                            }
                        }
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
                    <div
                        class="mews-dialog-mic mews-dialog-mic--listening"
                        aria-hidden="true"
                    >
                        <svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                            <rect x="9" y="2" width="6" height="12" rx="3" />
                            <path d="M5 10a7 7 0 0 0 14 0" />
                            <line x1="12" y1="17" x2="12" y2="22" />
                        </svg>
                    </div>
                    <p class="mews-dialog-body">"Listening…"</p>
                    <p class="mews-dialog-body">
                        "Dictation is function phase: no speech engine is wired yet, so nothing is transcribed."
                    </p>
                    <button
                        type="button"
                        class="mews-dialog-close"
                        on:click=move |_| dictate_open.set(false)
                    >
                        "Cancel"
                    </button>
                </div>
            </Show>
            <Show when=move || rename_open.get()>
                <div
                    class="mews-overlay-backdrop"
                    on:click=move |_| rename_open.set(false)
                />
                <div class="mews-dialog" role="dialog" aria-label="Rename chat">
                    <h2 class="mews-dialog-title">"Rename chat"</h2>
                    <input
                        type="text"
                        class="mews-dialog-input"
                        aria-label="Chat name"
                        prop:value=move || rename_draft.get()
                        on:input=move |ev| rename_draft.set(event_target_value(&ev))
                    />
                    <button
                        type="button"
                        class="mews-dialog-primary"
                        on:click=move |_| {
                            let name = rename_draft.get();
                            if !name.trim().is_empty() {
                                chat_title.set(name);
                            }
                            rename_open.set(false);
                        }
                    >
                        "Save"
                    </button>
                    <button
                        type="button"
                        class="mews-dialog-close"
                        on:click=move |_| rename_open.set(false)
                    >
                        "Cancel"
                    </button>
                </div>
            </Show>
            <Show when=move || delete_confirm_open.get()>
                <div
                    class="mews-overlay-backdrop"
                    on:click=move |_| delete_confirm_open.set(false)
                />
                <div class="mews-dialog" role="dialog" aria-label="Delete chat">
                    <h2 class="mews-dialog-title">"Delete this chat?"</h2>
                    <p class="mews-dialog-body">
                        "This deletes the chat locally. The backend delete is function phase."
                    </p>
                    <button
                        type="button"
                        class="mews-danger-button"
                        on:click=move |_| {
                            chat_deleted.set(true);
                            delete_confirm_open.set(false);
                            show_toast("Chat deleted locally — Restore is available.");
                        }
                    >
                        "Delete"
                    </button>
                    <button
                        type="button"
                        class="mews-dialog-close"
                        on:click=move |_| delete_confirm_open.set(false)
                    >
                        "Cancel"
                    </button>
                </div>
            </Show>
            <Show when=move || msg_menu.get().is_some()>
                <div
                    class="mews-overlay-backdrop mews-overlay-backdrop--clear"
                    on:click=move |_| msg_menu.set(None)
                />
            </Show>
            <Show when=move || toast.get().is_some()>
                <div class="mews-toast" role="status">
                    {move || toast.get().unwrap_or_default()}
                </div>
            </Show>
        </div>
    }
}
