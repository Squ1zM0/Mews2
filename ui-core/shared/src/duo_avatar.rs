//! Two-orchestrator avatar pair (decision d23, fix pass 10).
//!
//! Every page that has an agent avatar bubble at the top shows TWO avatars,
//! NEMOUNON first and UNINIX second. The active orchestrator's avatar is
//! highlighted; NEMOUNON is the default active. Tapping an avatar switches
//! the active orchestrator in local UI state only; the backend routing is
//! Phase 2 and does not exist yet, so no backend behavior is faked.
//!
//! Art: `ui/app/assets/nemounon.webp` (calm, architectural) and
//! `ui/app/assets/uninix.webp` (sharp, binary), generated in-house, square,
//! flat solid style, no emoji. Served by Trunk via copy-dir from
//! `ui/app/assets`. If an image fails to load (for example a standalone
//! demo run without the assets), the disc falls back to the orchestrator's
//! initial letter, so the pair never renders broken.

use leptos::prelude::*;

/// One of the two main orchestrators.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Orchestrator {
    Nemounon,
    Unix,
}

impl Orchestrator {
    /// Default display name. User-customizable names ride with the Phase 2
    /// dual build; until then the defaults are what the avatar carries.
    pub fn default_name(self) -> &'static str {
        match self {
            Orchestrator::Nemounon => "NEMOUNON",
            Orchestrator::Unix => "UNINIX",
        }
    }

    /// Bundled avatar art, relative to the served app root.
    pub fn avatar_src(self) -> &'static str {
        match self {
            Orchestrator::Nemounon => "assets/nemounon.webp",
            Orchestrator::Unix => "assets/uninix.webp",
        }
    }

    /// Fallback initial shown if the art fails to load.
    pub fn initial(self) -> &'static str {
        match self {
            Orchestrator::Nemounon => "N",
            Orchestrator::Unix => "U",
        }
    }
}

/// Display size of the avatar pair.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DuoAvatarSize {
    /// Chat header: 44px discs.
    Small,
    /// Voice & avatar screen: 72px discs.
    Medium,
    /// Status identity header: 110px discs.
    Large,
}

impl DuoAvatarSize {
    fn px(self) -> u32 {
        match self {
            DuoAvatarSize::Small => 44,
            DuoAvatarSize::Medium => 72,
            DuoAvatarSize::Large => 110,
        }
    }
}

/// The two orchestrator avatars, side by side, NEMOUNON first.
/// Owns its own active-orchestrator signal (default NEMOUNON); tapping an
/// avatar switches it in local UI state only.
#[component]
pub fn DuoAvatar(
    #[prop(default = DuoAvatarSize::Medium)] size: DuoAvatarSize,
) -> impl IntoView {
    let active = RwSignal::new(Orchestrator::Nemounon);
    view! {
        <DuoAvatarStyles />
        <div class="duo-avatars" role="group" aria-label="Active orchestrator">
            <DuoAvatarButton orchestrator=Orchestrator::Nemounon active size />
            <DuoAvatarButton orchestrator=Orchestrator::Unix active size />
        </div>
    }
}

#[component]
fn DuoAvatarButton(
    orchestrator: Orchestrator,
    active: RwSignal<Orchestrator>,
    size: DuoAvatarSize,
) -> impl IntoView {
    let px = size.px();
    let letter_px = px * 2 / 5;
    let hidden = RwSignal::new(false);
    let is_active = move || active.get() == orchestrator;
    let role = if orchestrator == Orchestrator::Nemounon {
        "the Architect"
    } else {
        "the Executor"
    };
    view! {
        <button
            type="button"
            class=move || {
                if is_active() { "duo-avatar duo-active" } else { "duo-avatar" }
            }
            aria-pressed=move || is_active().to_string()
            aria-label=format!("{} avatar, {}", orchestrator.default_name(), role)
            on:click=move |_| active.set(orchestrator)
        >
            <span
                class="duo-avatar-disc"
                style:width=format!("{px}px")
                style:height=format!("{px}px")
            >
                <span
                    class="duo-avatar-letter"
                    style:font-size=format!("{letter_px}px")
                >
                    {orchestrator.initial()}
                </span>
                <img
                    class="duo-avatar-img"
                    src=orchestrator.avatar_src()
                    alt=format!("{} avatar", orchestrator.default_name())
                    style:display=move || {
                        if hidden.get() { "none" } else { "block" }
                    }
                    on:error=move |_| hidden.set(true)
                />
            </span>
            <span class="duo-avatar-name">{orchestrator.default_name()}</span>
        </button>
    }
}

/// Inline styles for the duo avatar pair, emitted by `DuoAvatar` itself so
/// the pair renders the same in the assembled app and in standalone demos.
#[component]
pub fn DuoAvatarStyles() -> impl IntoView {
    view! {
        <style>
            ".duo-avatars{display:flex;gap:14px;justify-content:center;align-items:flex-start}
            .duo-avatar{display:flex;flex-direction:column;align-items:center;gap:6px;background:none;border:0;padding:0;cursor:pointer}
            .duo-avatar-disc{position:relative;border-radius:50%;overflow:hidden;background:#1c1c1e;display:flex;align-items:center;justify-content:center;flex:none}
            .duo-avatar-letter{font-weight:700;color:#f5f5f7}
            .duo-avatar-img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover}
            .duo-avatar-name{font-size:11px;font-weight:700;letter-spacing:.04em;color:#8e8e93}
            .duo-avatar.duo-active .duo-avatar-name{color:#f5f5f7}
            .duo-avatar:not(.duo-active){opacity:.55}
            .duo-avatar.duo-active .duo-avatar-disc{box-shadow:0 0 0 2px #0a0a0c,0 0 0 4px #0a84ff}
            "
        </style>
    }
}
