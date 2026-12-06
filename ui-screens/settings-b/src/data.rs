//! Static data for the Settings batch two screens, transcribed from the
//! live iOS captures c13-c22 (Muse v18.3.0, Dec 5, 2026).
//! Nothing here is invented: where the capture cuts a line off, that is
//! noted in the comment on the row.

/// One voice from the Voice list screen (capture c17).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Voice {
    /// Display name, e.g. "Firm Stamp".
    pub name: &'static str,
    /// Trait line as shown under the name, e.g. "Masculine, American, Clear, Mid-range".
    pub traits: &'static str,
}

/// The voices visible in capture c17, in capture order. Firm Stamp is the
/// selected voice. Bubbly Pompom is the last row and its trait line is cut
/// off at the bottom edge of the capture; only "Feminine, Finnish, Bubbly"
/// is legible, so the row carries exactly that.
pub const VOICES: &[Voice] = &[
    Voice { name: "Firm Stamp", traits: "Masculine, American, Clear, Mid-range" },
    Voice { name: "Aria", traits: "Feminine, American, Friendly, Warm" },
    Voice { name: "Helio", traits: "Masculine, American, Gentle, Friendly" },
    Voice { name: "Neighborly Syrup", traits: "Masculine, Southern American, Deep, Fast" },
    Voice { name: "Soothing Ribbon", traits: "Feminine, British, Soothing, Polished" },
    Voice { name: "Boomy Mountain", traits: "Masculine, British, Deep, Regal" },
    Voice { name: "Engaging Plum", traits: "Masculine, Kenyan, Soothing, Engaging" },
    Voice { name: "Lilting Swing", traits: "Feminine, British, Friendly, Light" },
    Voice { name: "Fluid Hammock", traits: "Masculine, American, Friendly, Casual" },
    Voice { name: "Bubbly Pompom", traits: "Feminine, Finnish, Bubbly" },
];

/// The name of the selected voice in the captures.
pub const SELECTED_VOICE: &str = "Firm Stamp";

/// One chat-theme colour circle from the Appearance screen (capture c19).
/// The first circle is the agent avatar itself, not a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeColour {
    /// Label for the circle, used as accessible text.
    pub label: &'static str,
    /// CSS background for the circle. "avatar" means draw the avatar disc.
    pub css: &'static str,
}

/// Theme circles in capture order, left to right. The row wraps onto
/// further lines instead of scrolling horizontally; the orange circle
/// at the right edge is cut off in the capture, so it is listed last
/// with the colour as seen.
pub const THEME_COLOURS: &[ThemeColour] = &[
    ThemeColour { label: "Avatar", css: "avatar" },
    ThemeColour { label: "Pale blue", css: "#bfe3f5" },
    ThemeColour { label: "Black", css: "#000000" },
    ThemeColour { label: "Beige", css: "#ddd3c4" },
    ThemeColour { label: "Sky blue", css: "#8ec9f0" },
    ThemeColour { label: "Lavender", css: "#cdb4f2" },
    ThemeColour { label: "Pink", css: "#f6a8c8" },
    ThemeColour { label: "Peach", css: "#f9c99a" },
];

/// One row of the Manage permissions card (capture c22).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PermissionCount {
    pub label: &'static str,
    pub count: u32,
}

/// Manage permissions counts, in capture order.
pub const PERMISSION_COUNTS: &[PermissionCount] = &[
    PermissionCount { label: "Connectors", count: 18 },
    PermissionCount { label: "Websites", count: 28 },
    PermissionCount { label: "Spaces", count: 8 },
    PermissionCount { label: "Scheduled tasks", count: 6 },
    PermissionCount { label: "Direct network protocols", count: 0 },
];

/// The three appearance modes (capture c19). System is checked.
pub const APPEARANCE_MODES: &[&str] = &["System", "Light", "Dark"];

/// Avatar appearance size options (capture c19 shows "Extra large").
pub const AVATAR_SIZES: &[&str] = &["Small", "Medium", "Large", "Extra large"];

/// Avatar appearance background options (capture c19 shows "System").
pub const AVATAR_BACKGROUNDS: &[&str] = &["System", "Light", "Dark"];
