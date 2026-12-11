//! Pure view models derived from config and the driftwm feed.

pub mod desktops;
pub mod feed;
pub mod panel;

pub use desktops::{DesktopSet, DesktopState, DesktopView};
pub use feed::FeedState;
pub use panel::PanelState;
