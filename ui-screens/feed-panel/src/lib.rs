//! Mews2 Feed, side panel, and long-press menu.
//!
//! Cloned from the live Muse iOS captures, Muse v18.3.0 on iPhone 17 Pro,
//! Dec 5 2026. Source captures and the field-by-field observations live in
//! `~/workspace/mews2/UI-SHAPE.xml`, entries c35-c39 and c48-c49.
//!
//! Self-contained: this crate defines its own small components, since the
//! shared component set from the S5 UI core agent may not exist yet. When
//! that set lands, these local components should be swapped for the shared
//! ones, keeping the same props and the same rendered shape.
//!
//! Data here is sample data taken verbatim from the captures. Live data
//! arrives later through the API routes in `build/api/`; nothing here calls
//! a network endpoint and nothing here touches a real account.

pub mod components;
pub mod data;
pub mod feed;
pub mod feed_instructions;
pub mod long_press;
pub mod side_panel;

pub use feed::FeedScreen;
pub use feed_instructions::FeedInstructionsEditor;
pub use long_press::LongPressMenu;
pub use side_panel::SidePanel;
