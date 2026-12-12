//! Appearance page: top tabs and the active tab body.

use iced::widget::{button, column, container, row, text};
use iced::{Element, Length};

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::pages::themes;

/// Tabs across the top of Appearance; S3–S6 fill the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppearanceTab {
    #[default]
    Themes,
    Fonts,
    Shapes,
    Components,
    Cursors,
    Windows,
}

/// Every tab, in display order.
pub const ALL: &[AppearanceTab] = &[
    AppearanceTab::Themes,
    AppearanceTab::Fonts,
    AppearanceTab::Shapes,
    AppearanceTab::Components,
    AppearanceTab::Cursors,
    AppearanceTab::Windows,
];

impl AppearanceTab {
    /// Tab label, also the placeholder heading.
    pub fn title(self) -> &'static str {
        match self {
            Self::Themes => "Themes",
            Self::Fonts => "Fonts",
            Self::Shapes => "Shapes",
            Self::Components => "Components",
            Self::Cursors => "Cursors",
            Self::Windows => "Windows",
        }
    }
}

/// Top tabs plus the body of the active tab.
pub fn view<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let mut tabs = row![].spacing(4);
    for tab in ALL {
        tabs = tabs.push(
            button(text(tab.title()).size(14.0))
                .padding([8, 14])
                .style(design::rail_button(theme, state.appearance_tab == *tab))
                .on_press(Message::AppearanceTab(*tab)),
        );
    }
    let body: Element<'a, Message> = match state.appearance_tab {
        AppearanceTab::Themes => themes::view(state),
        AppearanceTab::Fonts => crate::pages::fonts::view(state),
        AppearanceTab::Shapes => crate::pages::shapes::view(state),
        AppearanceTab::Components => crate::pages::components::view(state),
        AppearanceTab::Cursors => crate::pages::cursors::view(state),
        tab => container(design::page_title(tab.title(), theme))
            .padding([24, 8])
            .height(Length::Fill)
            .into(),
    };
    container(column![tabs, body].spacing(18))
        .width(Length::Fill)
        .max_width(design::CONTENT_MAX_WIDTH)
        .height(Length::Fill)
        .padding([0, 8])
        .into()
}
