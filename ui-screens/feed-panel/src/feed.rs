//! Feed main screen, capture c36.
//!
//! Dark mode. Header: hamburger left, Cobalt avatar centered with the name
//! pill below it, sliders icon right. Heading "Feed". The prompt pill shows
//! the feed prompt truncated with an ellipsis. Each post has an icon at the
//! left of a bold title, body text with the source as a blue link, an
//! optional deadline card with a pink top edge, and an action row: heart,
//! comment, "Let's do it" with a sparkle icon, age, and an info icon.

use crate::components::{BG, LINK, MUTED, PINK, SURFACE, TEXT};
use crate::data::{Deadline, FeedPost, FEED_PROMPT, SAMPLE_POSTS};
use leptos::prelude::*;

/// The whole Feed screen: header, heading, prompt pill, and post list.
#[component]
pub fn FeedScreen() -> impl IntoView {
    view! {
        <div style=format!("background:{BG};color:{TEXT};min-height:100vh;padding:0 16px 120px;font-family:-apple-system,Helvetica,Arial,sans-serif;")>
            <header style="display:flex;align-items:flex-start;justify-content:space-between;padding:12px 0 8px;">
                <span style="font-size:28px;line-height:48px;">"☰"</span>
                <span style="text-align:center;">
                    <span style="display:block;font-size:64px;line-height:1;">"🧑‍🚀"</span>
                    <span style=format!("display:inline-block;background:{SURFACE};border-radius:999px;padding:4px 16px;font-size:18px;")>
                        "Cobalt"
                    </span>
                </span>
                <span style="font-size:28px;line-height:48px;">"🎚️"</span>
            </header>
            <h1 style="font-size:34px;font-weight:700;margin:24px 0 12px;">"Feed"</h1>
            <FeedPromptPill prompt=FEED_PROMPT />
            <div>
                {SAMPLE_POSTS.iter().map(|post| view! { <FeedPostCard post=post.clone() /> }).collect_view()}
            </div>
        </div>
    }
}

/// The prompt pill under the heading. The full prompt is truncated with an
/// ellipsis, exactly as in the capture.
#[component]
pub fn FeedPromptPill(prompt: &'static str) -> impl IntoView {
    let truncated = truncate_prompt(prompt);
    view! {
        <div style=format!(
            "background:{SURFACE};border-radius:999px;padding:14px 20px;color:{MUTED};font-size:18px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-bottom:20px;"
        )>
            {truncated}
        </div>
    }
}

/// Truncate the prompt the way the capture shows it: keep the start and
/// end with an ellipsis. The capture shows
/// "Make me a feed only about available voice...".
fn truncate_prompt(prompt: &'static str) -> String {
    const KEEP: usize = 38;
    if prompt.chars().count() <= KEEP {
        return prompt.to_string();
    }
    let head: String = prompt.chars().take(KEEP).collect();
    format!("{head}...")
}

/// One Feed post card.
#[component]
pub fn FeedPostCard(post: FeedPost) -> impl IntoView {
    let deadline = post.deadline.clone();
    view! {
        <article style="padding:20px 0;border-bottom:1px solid #2c2c2e;">
            <div style="display:flex;gap:12px;">
                <span style="font-size:36px;line-height:1.2;">{post.icon}</span>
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
                <button aria-label="Like" style="background:none;border:none;font-size:30px;cursor:pointer;">"♡"</button>
                <button aria-label="Comment" style="background:none;border:none;font-size:28px;cursor:pointer;">"💬"</button>
                <button style="background:none;border:none;color:#e5e5e7;font-size:19px;cursor:pointer;display:flex;align-items:center;gap:8px;">
                    <span>"✨"</span><span>"Let's do it"</span>
                </button>
                <span style="margin-left:auto;display:flex;align-items:center;gap:10px;color:#8e8e93;font-size:18px;">
                    <span>{post.age}</span>
                    <button aria-label="About this post" style="background:none;border:none;color:#e5e5e7;font-size:24px;cursor:pointer;">"ⓘ"</button>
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
