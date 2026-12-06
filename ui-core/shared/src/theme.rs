//! Theme constants for the Mews2 dark UI, taken from the live captures.
//! The app follows the system theme; these are the dark values seen in
//! c40-c44 (Muse v18.3.0, iPhone 17 Pro). Light values are not captured
//! for the status screen, so only dark is defined here.

/// Near-black page background.
pub const BG: &str = "#000000";
/// Dark grey surface: pills, cards, rows, tab bar.
pub const SURFACE: &str = "#1c1c1e";
/// Slightly lighter surface: the selected tab segment inside the tab pill.
pub const SURFACE_SELECTED: &str = "#2c2c2e";
/// Primary foreground text.
pub const TEXT: &str = "#ffffff";
/// Secondary foreground text: subtitles, timestamps, meta lines.
pub const MUTED: &str = "#8e8e93";
/// iOS blue: primary action pills (Allow, Create an email).
pub const BLUE: &str = "#0a84ff";
/// Connected green: the lightning badge and the Active dot.
pub const GREEN: &str = "#30d158";
/// Destructive red: used by Delete rows elsewhere, kept here for the set.
pub const RED: &str = "#ff453a";
/// Corner radius of the big tab pill and of cards.
pub const RADIUS_PILL: &str = "999px";
/// Corner radius of list rows and content cards.
pub const RADIUS_CARD: &str = "20px";
