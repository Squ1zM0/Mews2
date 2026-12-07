//! Shared components: Pill, Toggle, ListRow, Card, TabPill.
//!
//! Each component mirrors one shape from the live captures. They are the
//! shared set the other UI screens build on.

pub mod card;
pub mod list_row;
pub mod pill;
pub mod tab_pill;
pub mod toggle;

pub use card::Card;
pub use list_row::ListRow;
pub use pill::Pill;
pub use tab_pill::TabPill;
pub use toggle::{Toggle, ToggleStyles};
