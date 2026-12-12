//! Desktop page: top tabs and the active tab body.

use iced::widget::{button, column, container, row, text};
use iced::{Element, Length};

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::pages::terminal;

/// Tabs across the top of Desktop; S8 fills Infinity Desktop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DesktopTab {
    #[default]
    Terminal,
    InfinityDesktop,
}

/// Every tab, in display order.
pub const ALL: &[DesktopTab] = &[DesktopTab::Terminal, DesktopTab::InfinityDesktop];

impl DesktopTab {
    /// Tab label, also the placeholder heading.
    pub fn title(self) -> &'static str {
        match self {
            Self::Terminal => "Terminal",
            Self::InfinityDesktop => "Infinity Desktop",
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
                .style(design::rail_button(theme, state.desktop_tab == *tab))
                .on_press(Message::DesktopTab(*tab)),
        );
    }
    let body: Element<'a, Message> = match state.desktop_tab {
        DesktopTab::Terminal => terminal::view(state),
        DesktopTab::InfinityDesktop => container(design::page_title(
            DesktopTab::InfinityDesktop.title(),
            theme,
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding([0, 8])
        .into(),
    };
    container(column![tabs, body].spacing(18))
        .width(Length::Fill)
        .max_width(design::CONTENT_MAX_WIDTH)
        .height(Length::Fill)
        .padding([0, 8])
        .into()
}
