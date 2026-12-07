//! Feed main screen, capture c36.
//!
//! Dark mode. Header: hamburger left, the two orchestrator avatars
//! (NEMOUNON first, UNINIX second, decision d23, fix pass 10) centered
//! with their names beneath, sliders button right. Heading "Feed". The prompt pill is
//! a wrapping text area holding the feed prompt. Each post has an SVG icon at
//! the left of a bold title, body text with the source as a blue link, an
//! optional deadline card with a pink top edge, and an action row: heart,
//! comment, "Let's do it" with a sparkle icon, age, and an info icon.
//!
//! Fix pass 13: every control on this screen works at frame level.
//! The hamburger opens a navigation drawer (same pattern and destination
//! keys as the tabs `NavDrawer`); the sliders open the feed instructions
//! editor; Like toggles a local liked state; Comment opens an inline
//! composer that appends to a local comment list; "Let's do it" routes to
//! chat/agent through `on_navigate`; the info icon opens a post-info
//! dialog; the source name links to the post's real URL from `data.rs`.
//! The pill and the editor share ONE saved-prompt signal (see
//! `feed_prompt_signal`); generation itself is backend work, function
//! phase — Save persists the brief locally and the editor says so.

use crate::components::{BG, LINK, MUTED, PINK, RED, SURFACE, TEXT};
use crate::data::{Deadline, FeedPost, FEED_PROMPT, SAMPLE_POSTS};
use crate::feed_instructions::FeedInstructionsEditor;
use leptos::ev;
use leptos::prelude::*;
use mews2_shared::{DuoAvatar, DuoAvatarSize};
use std::sync::OnceLock;

/// localStorage key for the saved feed prompt (fix pass 13, #32).
const FEED_PROMPT_KEY: &str = "mews2-feed-prompt";

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// The ONE saved feed prompt signal (fix pass 13, #32). The pill and the
/// instructions editor both read and write this signal, so there is no
/// second copy to drift. Initialised from localStorage when a saved brief
/// exists, otherwise from `FEED_PROMPT`. The editor keeps its own draft
/// on top of this (so Cancel can revert and Save can stay greyed out
/// while unchanged); Save commits the draft here.
static FEED_PROMPT_STATE: OnceLock<RwSignal<String>> = OnceLock::new();

pub fn feed_prompt_signal() -> RwSignal<String> {
    *FEED_PROMPT_STATE.get_or_init(|| {
        let saved = local_storage()
            .and_then(|s| s.get_item(FEED_PROMPT_KEY).ok())
            .flatten();
        RwSignal::new(saved.unwrap_or_else(|| FEED_PROMPT.to_string()))
    })
}

/// Persist the saved brief to localStorage (fix pass 13, #32).
pub fn persist_feed_prompt(text: &str) {
    if let Some(storage) = local_storage() {
        let _ = storage.set_item(FEED_PROMPT_KEY, text);
    }
}

/// Slide-in navigation drawer opened by the Feed hamburger (fix pass 13,
/// #2/#34). Same pattern and destination keys as the tabs `NavDrawer`:
/// tapping an item runs `on_navigate` with the destination key ("chat",
/// "feed", "ideas", "goals", "library", "settings", "status") when the
/// caller supplies it, then closes; with no callback it only closes,
/// which is the standalone-demo behaviour. Navigation itself is owned by
/// the app shell, which maps the keys to screens — the app must pass its
/// navigate callback to `FeedScreen` for the drawer items (and "Let's do
/// it") to actually switch screens.
#[component]
fn FeedNavDrawer(
    on_close: Callback<()>,
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let handle = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" {
            on_close.run(());
        }
    });
    on_cleanup(move || handle.remove());
    let navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let close = Callback::new(move |_| on_close.run(()));
    let items = [
        ("Chat", "chat"),
        ("Feed", "feed"),
        ("Ideas", "ideas"),
        ("Goals", "goals"),
        ("Library", "library"),
        ("Settings", "settings"),
        ("Status", "status"),
    ];
    view! {
        <div
            style="position:fixed;inset:0;background:rgba(0,0,0,.55);z-index:60;"
            on:click=move |_| close.run(())
        ></div>
        <div
            role="dialog"
            aria-label="Menu"
            style=format!(
                "position:fixed;top:0;left:0;bottom:0;width:min(320px,85vw);background:{SURFACE};border-right:1px solid #333;z-index:61;padding:16px;display:flex;flex-direction:column;gap:4px;font-family:-apple-system,Helvetica,Arial,sans-serif;"
            )
        >
            <div style="display:flex;align-items:center;justify-content:space-between;">
                <span style="font-size:20px;font-weight:700;padding:8px 12px;">"Menu"</span>
                <button
                    type="button"
                    aria-label="Close menu"
                    on:click=move |_| close.run(())
                    style="width:48px;height:48px;border-radius:50%;background:#1c1c1e;border:1px solid #333;color:#fff;font-size:22px;display:flex;align-items:center;justify-content:center;cursor:pointer;"
                >
                    "✕"
                </button>
            </div>
            {items
                .iter()
                .map(|(label, key)| {
                    let label = *label;
                    let key = *key;
                    view! {
                        <button
                            type="button"
                            on:click=move |_| {
                                navigate.run(key);
                                on_close.run(());
                            }
                            style="display:flex;align-items:center;width:100%;background:transparent;border:0;color:#fff;font-size:18px;padding:14px 12px;border-radius:12px;cursor:pointer;text-align:left;"
                        >
                            {label}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

/// The whole Feed screen: header, heading, prompt pill, and post list.
/// `on_navigate` is the app's destination callback (same keys as the
/// tabs drawer); the app currently mounts `<FeedScreen />` with no props,
/// so until the app passes its callback the drawer items and "Let's do
/// it" give local feedback only — see `FeedPostCard`.
#[component]
pub fn FeedScreen(
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let (drawer_open, set_drawer_open) = signal(false);
    let (editor_open, set_editor_open) = signal(false);
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    view! {
        <div style=format!("background:{BG};color:{TEXT};min-height:100vh;padding:0 16px 40px;font-family:-apple-system,Helvetica,Arial,sans-serif;")>
            <header style="display:flex;align-items:flex-start;justify-content:space-between;padding:12px 0 8px;">
                <button
                    type="button"
                    aria-label="Menu"
                    on:click=move |_| set_drawer_open.set(true)
                    style="width:48px;height:48px;background:none;border:none;color:#ffffff;font-size:28px;line-height:1;cursor:pointer;display:flex;align-items:center;justify-content:center;"
                >
                    "☰"
                </button>
                <DuoAvatar size=DuoAvatarSize::Small />
                <button
                    aria-label="Feed filters"
                    on:click=move |_| set_editor_open.set(true)
                    style="width:48px;height:48px;background:none;border:none;color:#ffffff;font-size:28px;line-height:1;cursor:pointer;display:flex;align-items:center;justify-content:center;"
                >
                    <FeedIcon kind="sliders" />
                </button>
            </header>
            <h1 style="font-size:34px;font-weight:700;margin:24px 0 12px;">"Feed"</h1>
            <FeedPromptPill />
            <div>
                {SAMPLE_POSTS
                    .iter()
                    .map(|post| {
                        view! { <FeedPostCard post=post.clone() on_navigate=on_navigate /> }
                    })
                    .collect_view()}
            </div>
            {move || {
                if drawer_open.get() {
                    view! {
                        <FeedNavDrawer
                            on_close=Callback::new(move |_| set_drawer_open.set(false))
                            on_navigate=on_navigate
                        />
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            {move || {
                if editor_open.get() {
                    view! {
                        <div style=format!(
                            "position:fixed;inset:0;z-index:50;overflow-y:auto;background:{BG};"
                        )>
                            <FeedInstructionsEditor on_close=Callback::new(move |_| {
                                set_editor_open.set(false)
                            }) />
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
        </div>
    }
}

/// The prompt pill under the heading. A wrapping text area holding the
/// feed prompt, so the full prompt stays readable inside the column
/// instead of running off the right edge as a single-line input did.
/// Fix pass 13, #32: the pill edits the ONE shared saved-prompt signal
/// (`feed_prompt_signal`), the same signal the instructions editor
/// saves to — typing here updates the saved brief (persisted to
/// localStorage on every keystroke) and the editor sees the same text.
#[component]
pub fn FeedPromptPill() -> impl IntoView {
    let prompt = feed_prompt_signal();
    view! {
        <textarea
            prop:value=move || prompt.get()
            on:input=move |ev| {
                let text = event_target_value(&ev);
                prompt.set(text.clone());
                persist_feed_prompt(&text);
            }
            placeholder="Describe your feed…"
            aria-label="Feed prompt"
            rows="3"
            style=format!(
                "display:block;width:100%;box-sizing:border-box;background:{SURFACE};border:none;outline:none;border-radius:999px;padding:14px 20px;color:{TEXT};font-size:18px;line-height:1.4;margin-bottom:20px;font-family:inherit;resize:none;"
            )
        />
    }
}

/// One Feed post card. Fix pass 13, #2/#33/#49:
/// - renders the kicker (when present) and category from the post data;
/// - the source name links to the post's real URL (`source_url`), never "#";
/// - Like toggles a local liked state (filled red heart);
/// - Comment opens an inline composer that appends to a local list;
/// - "Let's do it" routes to chat/agent via `on_navigate` ("chat") and
///   shows "Opening chat…" as its frame feedback;
/// - the info icon opens a post-info dialog.
#[component]
pub fn FeedPostCard(
    post: FeedPost,
    #[prop(optional)] on_navigate: Option<Callback<&'static str>>,
) -> impl IntoView {
    let on_navigate = on_navigate.unwrap_or_else(|| Callback::new(|_| {}));
    let (liked, set_liked) = signal(false);
    let (composer_open, set_composer_open) = signal(false);
    let (draft, set_draft) = signal(String::new());
    let (comments, set_comments) = signal(Vec::<String>::new());
    let (info_open, set_info_open) = signal(false);
    let (doing_it, set_doing_it) = signal(false);
    let deadline = post.deadline.clone();
    let (kicker, category, title, body, source, source_url, age) = (
        post.kicker,
        post.category,
        post.title,
        post.body,
        post.source,
        post.source_url,
        post.age,
    );
    view! {
        <article style="padding:20px 0;border-bottom:1px solid #2c2c2e;">
            <div style="display:flex;gap:12px;">
                <span style="font-size:28px;line-height:1;flex:none;color:#e5e5e7;">
                    <FeedIcon kind=post.icon />
                </span>
                <div style="flex:1;">
                    {if !kicker.is_empty() {
                        view! {
                            <div style=format!(
                                "color:{MUTED};font-size:15px;font-weight:700;letter-spacing:0.5px;text-transform:uppercase;margin-bottom:4px;"
                            )>{kicker}</div>
                        }
                            .into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }}
                    <div style=format!(
                        "color:{MUTED};font-size:16px;font-weight:600;margin-bottom:6px;"
                    )>{category}</div>
                    <h2 style="font-size:24px;font-weight:700;line-height:1.25;margin:0 0 10px;">
                        {title}
                    </h2>
                    <p style="font-size:19px;line-height:1.45;margin:0;color:#e5e5e7;">
                        <a
                            href=source_url
                            target="_blank"
                            rel="noopener noreferrer"
                            style=format!("color:{LINK};text-decoration:none;")
                        >
                            {source}
                        </a>
                        {body}
                    </p>
                </div>
            </div>
            {deadline.map(|d| view! { <DeadlineCard deadline=d /> })}
            <div style="display:flex;align-items:center;gap:28px;margin-top:18px;color:#e5e5e7;">
                <button
                    aria-label="Like"
                    aria-pressed=move || liked.get()
                    on:click=move |_| set_liked.update(|l| *l = !*l)
                    style=move || {
                        format!(
                            "background:none;border:none;color:{};font-size:24px;line-height:1;cursor:pointer;padding:0;display:flex;",
                            if liked.get() { RED } else { "#e5e5e7" },
                        )
                    }
                >
                    {move || {
                        if liked.get() {
                            view! { <FeedIcon kind="heart-filled" /> }.into_any()
                        } else {
                            view! { <FeedIcon kind="heart" /> }.into_any()
                        }
                    }}
                </button>
                <button
                    aria-label="Comment"
                    aria-expanded=move || composer_open.get()
                    on:click=move |_| set_composer_open.update(|c| *c = !*c)
                    style="background:none;border:none;color:#e5e5e7;font-size:24px;line-height:1;cursor:pointer;padding:0;display:flex;"
                >
                    <FeedIcon kind="comment" />
                </button>
                <button
                    on:click=move |_| {
                        set_doing_it.set(true);
                        on_navigate.run("chat");
                    }
                    style="background:none;border:none;color:#e5e5e7;font-size:19px;cursor:pointer;display:flex;align-items:center;gap:8px;padding:0;"
                >
                    <span style="font-size:20px;line-height:1;display:flex;">
                        <FeedIcon kind="sparkle" />
                    </span>
                    <span>{move || if doing_it.get() { "Opening chat…" } else { "Let's do it" }}</span>
                </button>
                <span style="margin-left:auto;display:flex;align-items:center;gap:10px;color:#8e8e93;font-size:18px;">
                    <span>{age}</span>
                    <button
                        aria-label="About this post"
                        on:click=move |_| set_info_open.set(true)
                        style="background:none;border:none;color:#e5e5e7;font-size:24px;line-height:1;cursor:pointer;padding:0;display:flex;"
                    >
                        <FeedIcon kind="info" />
                    </button>
                </span>
            </div>
            {move || {
                if composer_open.get() {
                    view! {
                        <div style="margin-top:14px;">
                            <textarea
                                prop:value=draft
                                on:input=move |ev| set_draft.set(event_target_value(&ev))
                                placeholder="Add a comment…"
                                aria-label="Add a comment"
                                rows="2"
                                style=format!(
                                    "display:block;width:100%;box-sizing:border-box;background:{SURFACE};border:none;outline:none;border-radius:16px;padding:12px 16px;color:{TEXT};font-size:17px;line-height:1.4;font-family:inherit;resize:none;"
                                )
                            />
                            <div style="display:flex;gap:10px;margin-top:10px;">
                                <button
                                    on:click=move |_| {
                                        let text = draft.get().trim().to_string();
                                        if !text.is_empty() {
                                            set_comments.update(|list| list.push(text));
                                            set_draft.set(String::new());
                                        }
                                    }
                                    style="background:#0a84ff;color:#fff;border:none;border-radius:999px;padding:10px 22px;font-size:17px;font-weight:600;cursor:pointer;"
                                >
                                    "Post"
                                </button>
                                <button
                                    on:click=move |_| {
                                        set_draft.set(String::new());
                                        set_composer_open.set(false);
                                    }
                                    style=format!(
                                        "background:{SURFACE};color:{TEXT};border:none;border-radius:999px;padding:10px 22px;font-size:17px;cursor:pointer;"
                                    )
                                >
                                    "Cancel"
                                </button>
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
            <div>
                {move || {
                    comments
                        .get()
                        .into_iter()
                        .map(|c| {
                            view! {
                                <div style="font-size:17px;line-height:1.4;margin-top:10px;color:#e5e5e7;">
                                    <span style=format!("color:{MUTED};")>"You · "</span>
                                    {c}
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>
            {move || {
                if info_open.get() {
                    view! {
                        <div
                            role="dialog"
                            aria-label="About this post"
                            style="position:fixed;inset:0;background:rgba(0,0,0,.6);z-index:70;display:flex;align-items:center;justify-content:center;padding:24px;"
                            on:click=move |_| set_info_open.set(false)
                        >
                            <div
                                on:click=move |ev| ev.stop_propagation()
                                style=format!(
                                    "background:{SURFACE};border-radius:20px;padding:24px;width:min(420px,100%);color:{TEXT};font-family:-apple-system,Helvetica,Arial,sans-serif;"
                                )
                            >
                                <h3 style="font-size:22px;font-weight:700;margin:0 0 12px;">
                                    {title}
                                </h3>
                                <p style=format!(
                                    "font-size:17px;line-height:1.45;margin:0 0 8px;color:{MUTED};"
                                )>
                                    {if !kicker.is_empty() {
                                        format!("{kicker} · {category}")
                                    } else {
                                        category.to_string()
                                    }}
                                </p>
                                <p style="font-size:17px;line-height:1.45;margin:0 0 8px;">
                                    "Source: "
                                    <a
                                        href=source_url
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        style=format!("color:{LINK};text-decoration:none;")
                                    >
                                        {source}
                                    </a>
                                </p>
                                <p style=format!(
                                    "font-size:17px;line-height:1.45;margin:0 0 20px;color:{MUTED};"
                                )>
                                    {format!("Posted {age} ago")}
                                </p>
                                <button
                                    on:click=move |_| set_info_open.set(false)
                                    style="width:100%;background:#2c2c2e;color:#fff;border:none;border-radius:999px;padding:14px 0;font-size:18px;cursor:pointer;"
                                >
                                    "Close"
                                </button>
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! { <div></div> }.into_any()
                }
            }}
        </article>
    }
}

/// The deadline card inside a post. Pink-to-purple top edge, a calendar
/// chip on the left (red month, big day number, weekday), and the heading,
/// instruction, pink countdown, and time on the right.
#[component]
pub fn DeadlineCard(deadline: Deadline) -> impl IntoView {
    view! {
        <div style=format!(
            "margin:20px 0 0 48px;background:{SURFACE};border-radius:20px;overflow:hidden;"
        )>
            <div style="height:6px;background:linear-gradient(90deg,#ff7ab8,#a78bfa);"></div>
            <div style="display:flex;gap:20px;padding:20px;">
                <div style="text-align:center;background:#262628;border-radius:14px;overflow:hidden;min-width:92px;align-self:flex-start;">
                    <div style="background:#ff3b30;color:#fff;font-weight:700;padding:6px 0;font-size:17px;">
                        {deadline.month}
                    </div>
                    <div style="font-size:44px;font-weight:800;line-height:1.1;padding:6px 0 0;">
                        {deadline.day}
                    </div>
                    <div style=format!("color:{MUTED};font-size:17px;padding-bottom:10px;")>
                        {deadline.weekday}
                    </div>
                </div>
                <div>
                    <div style="font-size:22px;font-weight:700;">{deadline.heading}</div>
                    <div style="font-size:19px;line-height:1.35;margin-top:4px;">{deadline.instruction}</div>
                    <div style=format!("color:{PINK};font-size:30px;font-weight:800;margin-top:10px;")>
                        {deadline.countdown}
                    </div>
                    <div style=format!("color:{MUTED};font-size:19px;margin-top:4px;")>{deadline.time}</div>
                </div>
            </div>
        </div>
    }
}

/// One inline SVG line icon, in the same style as the header icons in
/// `ui-core/shell/src/icons.rs`: 24x24 viewBox, `currentColor`, 2px stroke.
/// The svg sizes itself to the parent's font size (`1em`), so one size per
/// role is set by the wrapping element. `kind` is "mic" | "film" | "heart"
/// | "heart-filled" | "comment" | "sparkle" | "info" | "sliders".
#[component]
fn FeedIcon(kind: &'static str) -> impl IntoView {
    match kind {
        "mic" => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z" />
                <path d="M19 10v2a7 7 0 0 1-14 0v-2" />
                <line x1="12" y1="19" x2="12" y2="23" />
                <line x1="8" y1="23" x2="16" y2="23" />
            </svg>
        }
        .into_any(),
        "film" => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <rect x="2" y="2" width="20" height="20" rx="2.18" />
                <line x1="7" y1="2" x2="7" y2="22" />
                <line x1="17" y1="2" x2="17" y2="22" />
                <line x1="2" y1="12" x2="22" y2="12" />
                <line x1="2" y1="7" x2="7" y2="7" />
                <line x1="2" y1="17" x2="7" y2="17" />
                <line x1="17" y1="17" x2="22" y2="17" />
                <line x1="17" y1="7" x2="22" y2="7" />
            </svg>
        }
        .into_any(),
        "heart" => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" />
            </svg>
        }
        .into_any(),
        "heart-filled" => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z" />
            </svg>
        }
        .into_any(),
        "comment" => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z" />
            </svg>
        }
        .into_any(),
        "sparkle" => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="M12 2l1.8 6.2L20 10l-6.2 1.8L12 18l-1.8-6.2L4 10l6.2-1.8L12 2z" />
            </svg>
        }
        .into_any(),
        "info" => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <circle cx="12" cy="12" r="10" />
                <line x1="12" y1="16" x2="12" y2="12" />
                <line x1="12" y1="8" x2="12.01" y2="8" />
            </svg>
        }
        .into_any(),
        "sliders" => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <line x1="4" y1="21" x2="4" y2="14" />
                <line x1="4" y1="10" x2="4" y2="3" />
                <line x1="12" y1="21" x2="12" y2="12" />
                <line x1="12" y1="8" x2="12" y2="3" />
                <line x1="20" y1="21" x2="20" y2="16" />
                <line x1="20" y1="12" x2="20" y2="3" />
                <line x1="1" y1="14" x2="7" y2="14" />
                <line x1="9" y1="8" x2="15" y2="8" />
                <line x1="17" y1="16" x2="23" y2="16" />
            </svg>
        }
        .into_any(),
        _ => view! {
            <svg width="1em" height="1em" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            </svg>
        }
        .into_any(),
    }
}
