//! Shared widgets: stateless, take primitives plus a [`crate::theme::Theme`].

pub mod card;
pub mod icon;
pub mod pill;
pub mod ring;
pub mod shape;
pub mod slider;
pub mod wave;

pub use card::{card, card_width};
pub use icon::icon;
pub use pill::pill;
pub use shape::{shape_fill, shape_view};
