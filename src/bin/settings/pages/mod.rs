//! Page routing for the settings window.

use iced::Element;

use cookieshell::theme::Theme;

use crate::design;

pub mod appearance;
pub mod components;
pub mod cursors;
pub mod desktop;
pub mod fonts;
pub mod infinity;
pub mod shapes;
pub mod terminal;
pub mod themes;
pub mod windows;

/// Pages reachable from the rail; Home is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    Wallpaper,
    Appearance,
    Desktop,
}

impl Page {
    /// Parse a page name, case-insensitively.
    ///
    /// Reserved for name-based routing; tests pin the accepted names.
    #[allow(dead_code)]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "home" => Some(Self::Home),
            "wallpaper" => Some(Self::Wallpaper),
            "appearance" => Some(Self::Appearance),
            "desktop" => Some(Self::Desktop),
            _ => None,
        }
    }

    /// Rail label and placeholder heading.
    pub fn title(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Wallpaper => "Wallpaper",
            Self::Appearance => "Appearance",
            Self::Desktop => "Desktop",
        }
    }

    /// Whether the page can be opened; Wallpaper is not built yet.
    pub fn enabled(self) -> bool {
        !matches!(self, Self::Wallpaper)
    }
}

/// Navigate to `target`, ignoring a disabled page.
pub fn navigate(current: Page, target: Page) -> Page {
    if target.enabled() { target } else { current }
}

/// Title-only body for pages that later tasks fill in.
pub fn placeholder<'a, M: 'a>(page: Page, theme: &Theme) -> Element<'a, M> {
    iced::widget::container(design::page_title(page.title(), theme))
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .padding([0, 8])
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_the_default_page() {
        assert_eq!(Page::default(), Page::Home);
    }

    #[test]
    fn navigation_reaches_enabled_pages() {
        assert_eq!(navigate(Page::Home, Page::Appearance), Page::Appearance);
        assert_eq!(navigate(Page::Appearance, Page::Desktop), Page::Desktop);
        assert_eq!(navigate(Page::Desktop, Page::Home), Page::Home);
    }

    #[test]
    fn navigation_ignores_the_disabled_wallpaper_page() {
        assert_eq!(navigate(Page::Home, Page::Wallpaper), Page::Home);
        assert_eq!(navigate(Page::Desktop, Page::Wallpaper), Page::Desktop);
    }

    #[test]
    fn names_parse_case_insensitively() {
        assert_eq!(Page::from_name("Home"), Some(Page::Home));
        assert_eq!(Page::from_name(" appearance "), Some(Page::Appearance));
        assert_eq!(Page::from_name("desktop"), Some(Page::Desktop));
        assert_eq!(Page::from_name("nope"), None);
    }
}
