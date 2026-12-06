//! Feed main screen, capture c36.
//!
//! Dark mode. Header: hamburger left, Cobalt avatar centered with the name
//! pill below it, sliders button right. Heading "Feed". The prompt pill is
//! a wrapping text area holding the feed prompt. Each post has an SVG icon at
//! the left of a bold title, body text with the source as a blue link, an
//! optional deadline card with a pink top edge, and an action row: heart,
//! comment, "Let's do it" with a sparkle icon, age, and an info icon.

use crate::components::{BG, LINK, MUTED, PINK, SURFACE, TEXT};
use crate::data::{Deadline, FeedPost, FEED_PROMPT, SAMPLE_POSTS};
use leptos::prelude::*;

/// The whole Feed screen: header, heading, prompt pill, and post list.
#[component]
pub fn FeedScreen() -> impl IntoView {
    view! {
        <div style=format!("background:{BG};color:{TEXT};min-height:100vh;padding:0 16px 40px;font-family:-apple-system,Helvetica,Arial,sans-serif;")>
            <header style="display:flex;align-items:flex-start;justify-content:space-between;padding:12px 0 8px;">
                <span style="font-size:28px;line-height:48px;">"☰"</span>
                <span style="text-align:center;">
                    <span style="display:block;font-size:64px;line-height:1;">"🧑‍🚀"</span>
                    <span style=format!("display:inline-block;background:{SURFACE};border-radius:999px;padding:4px 16px;font-size:18px;")>
                        "Cobalt"
                    </span>
                </span>
                <button
                    aria-label="Feed filters"
                    style="width:48px;height:48px;background:none;border:none;color:#ffffff;font-size:28px;line-height:1;cursor:pointer;display:flex;align-items:center;justify-content:center;"
                >
                    <FeedIcon kind="sliders" />
                </button>
            </header>
            <h1 style="font-size:34px;font-weight:700;margin:24px 0 12px;">"Feed"</h1>
            <FeedPromptPill prompt=FEED_PROMPT />
            <div>
                {SAMPLE_POSTS.iter().map(|post| view! { <FeedPostCard post=post.clone() /> }).collect_view()}
            </div>
        </div>
    }
}

/// The prompt pill under the heading. A wrapping text area holding the
/// feed prompt, so the full prompt stays readable inside the column
/// instead of running off the right edge as a single-line input did.
/// The filter panel itself is function phase; this input edits the
/// prompt text only.
#[component]
pub fn FeedPromptPill(prompt: &'static str) -> impl IntoView {
    let (value, set_value) = signal(prompt.to_string());
    view! {
        <textarea
            prop:value=value
            on:input=move |ev| set_value.set(event_target_value(&ev))
            placeholder="Describe your feed…"
            aria-label="Feed prompt"
            rows="3"
            style=format!(
                "display:block;width:100%;box-sizing:border-box;background:{SURFACE};border:none;outline:none;border-radius:999px;padding:14px 20px;color:{TEXT};font-size:18px;line-height:1.4;margin-bottom:20px;font-family:inherit;resize:none;"
            )
        />
    }
}

/// One Feed post card.
#[component]
pub fn FeedPostCard(post: FeedPost) -> impl IntoView {
    let deadline = post.deadline.clone();
    view! {
        <article style="padding:20px 0;border-bottom:1px solid #2c2c2e;">
            <div style="display:flex;gap:12px;">
                <span style="font-size:28px;line-height:1;flex:none;color:#e5e5e7;">
                    <FeedIcon kind=post.icon />
                </span>
                <div style="flex:1;">
                    <h2 style="font-size:24px;font-weight:700;line-height:1.25;margin:0 0 10px;">
                        {post.title}
                    </h2>
                    <p style="font-size:19px;line-height:1.45;margin:0;color:#e5e5e7;">
                        <a href="#" style=format!("color:{LINK};text-decoration:none;")>{post.source}</a>
                        {post.body}
                    </p>
                </div>
            </div>
            {deadline.map(|d| view! { <DeadlineCard deadline=d /> })}
            <div style="display:flex;align-items:center;gap:28px;margin-top:18px;color:#e5e5e7;">
                <button aria-label="Like" style="background:none;border:none;color:#e5e5e7;font-size:24px;line-height:1;cursor:pointer;padding:0;display:flex;">
                    <FeedIcon kind="heart" />
                </button>
                <button aria-label="Comment" style="background:none;border:none;color:#e5e5e7;font-size:24px;line-height:1;cursor:pointer;padding:0;display:flex;">
                    <FeedIcon kind="comment" />
                </button>
                <button style="background:none;border:none;color:#e5e5e7;font-size:19px;cursor:pointer;display:flex;align-items:center;gap:8px;padding:0;">
                    <span style="font-size:20px;line-height:1;display:flex;"><FeedIcon kind="sparkle" /></span><span>"Let's do it"</span>
                </button>
                <span style="margin-left:auto;display:flex;align-items:center;gap:10px;color:#8e8e93;font-size:18px;">
                    <span>{post.age}</span>
                    <button aria-label="About this post" style="background:none;border:none;color:#e5e5e7;font-size:24px;line-height:1;cursor:pointer;padding:0;display:flex;">
                        <FeedIcon kind="info" />
                    </button>
                </span>
            </div>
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
/// | "comment" | "sparkle" | "info" | "sliders".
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
