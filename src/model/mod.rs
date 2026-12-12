//! Pure view models derived from config and the driftwm feed.

pub mod desktops;
pub mod feed;
pub mod island;
pub mod lyrics;
pub mod music;
pub mod panel;

pub use desktops::{DesktopSet, DesktopState, DesktopView};
pub use feed::FeedState;
pub use island::{IslandModel, IslandState};
pub use panel::PanelState;
