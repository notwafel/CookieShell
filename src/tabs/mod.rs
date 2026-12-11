//! Panel tabs: one enum and one dispatch point for every tab body.

use iced::Element;

use crate::app::{App, Message};

/// Tabs shown in the expanded panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tab {
    #[default]
    Today,
    System,
    About,
    Music,
}

impl Tab {
    /// Panel content height for this tab, in logical pixels.
    pub fn height(self) -> u16 {
        match self {
            Self::Today => 420,
            Self::System => 380,
            Self::About => 340,
            Self::Music => 400,
        }
    }
}

/// Lyrics mode replaces the Music body with a taller scrolling view.
pub fn lyrics_height() -> u16 {
    220
}

/// Single dispatch point; each tab task extends this match arm.
pub fn view(_app: &App, _tab: Tab) -> Element<'_, Message> {
    iced::widget::container(iced::widget::text("")).into()
}
