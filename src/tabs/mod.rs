//! Panel tabs: one enum and one dispatch point for every tab body.

pub mod about;
pub mod lyrics;
pub mod music;
pub mod system;
pub mod today;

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
    /// Parse a config or IPC tab name, case-insensitively.
    pub fn from_name(name: &str) -> Option<Self> {
        if name.eq_ignore_ascii_case("today") {
            Some(Self::Today)
        } else if name.eq_ignore_ascii_case("system") {
            Some(Self::System)
        } else if name.eq_ignore_ascii_case("about") {
            Some(Self::About)
        } else if name.eq_ignore_ascii_case("music") {
            Some(Self::Music)
        } else {
            None
        }
    }

    /// Tab bar label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::System => "System",
            Self::About => "About",
            Self::Music => "Music",
        }
    }

    /// Total panel surface height for this tab, in logical pixels, including
    /// the tab bar. Tab bodies must fit inside it with `Length::Fill` and
    /// scroll when they overflow.
    pub fn height(self) -> u16 {
        match self {
            Self::Today => 420,
            Self::System => 380,
            Self::About => 340,
            Self::Music => 400,
        }
    }
}

/// Lyrics mode replaces the Music body with a short, three-line view.
pub fn lyrics_height() -> u16 {
    220
}

/// Whether the Music tab currently renders lyrics instead of the player.
pub fn lyrics_mode(app: &App) -> bool {
    app.panel.tab == Tab::Music && app.panel.lyrics
}

/// Single dispatch point; each tab task extends this match arm.
pub fn view(app: &App, tab: Tab) -> Element<'_, Message> {
    match tab {
        Tab::Today => today::view(app),
        Tab::System => system::view(app),
        Tab::About => about::view(app),
        Tab::Music if app.panel.lyrics => lyrics::view(app),
        Tab::Music => music::view(app),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_name_is_case_insensitive() {
        assert_eq!(Tab::from_name("today"), Some(Tab::Today));
        assert_eq!(Tab::from_name("System"), Some(Tab::System));
        assert_eq!(Tab::from_name("ABOUT"), Some(Tab::About));
        assert_eq!(Tab::from_name("Music"), Some(Tab::Music));
        assert_eq!(Tab::from_name("lyrics"), None);
        assert_eq!(Tab::from_name("wat"), None);
    }

    #[test]
    fn lyrics_toggle_switches_the_music_body() {
        let mut app = App::new(crate::config::Config::default());
        assert!(!lyrics_mode(&app));

        app.panel.open_tab(Tab::Music);
        let _ = app.update(Message::LyricsToggle);
        assert!(app.panel.lyrics);
        assert!(lyrics_mode(&app));

        let _ = app.update(Message::LyricsToggle);
        assert!(!app.panel.lyrics);
        assert!(!lyrics_mode(&app));
    }

    #[test]
    fn lyrics_mode_never_takes_over_another_tab() {
        let mut app = App::new(crate::config::Config::default());
        app.panel.open_tab(Tab::Today);
        app.panel.lyrics = true;
        assert!(!lyrics_mode(&app));
    }
}
