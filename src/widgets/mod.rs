//! Shared widgets: stateless, take primitives plus a [`crate::theme::Theme`].

pub mod card;
pub mod icon;
pub mod pill;
pub mod ring;
pub mod slider;

pub use card::{card, card_width};
pub use icon::icon;
pub use pill::pill;
