//! Expanded panel: tab pills over the selected tab body.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Background, Border, Element, Length};

use crate::app::{App, Message};
use crate::tabs::{self, Tab};
use crate::theme::Theme;
use crate::widgets::pill;

pub fn view(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let mut tabs = row![].spacing(6).align_y(Alignment::Center);
    for name in &app.cfg.island.tabs {
        let Some(tab) = Tab::from_name(name) else {
            continue;
        };
        tabs = tabs.push(pill(
            text(tab.label()).size(theme.text.size),
            tab == app.panel.tab,
            Some(Message::IslandTab(tab)),
            theme,
        ));
    }

    container(column![tabs, tabs::view(app, app.panel.tab)].spacing(10))
        .padding(theme.metrics.bar_padding as u16)
        .width(Length::Fill)
        .height(Length::Fixed(f32::from(app.panel.height())))
        .style(move |_| panel_style(theme))
        .into()
}

fn panel_style(theme: &Theme) -> container::Style {
    container::Style {
        text_color: Some(theme.palette.fg),
        background: Some(Background::Color(theme.palette.bg)),
        border: Border {
            color: theme.palette.border,
            width: 1.0,
            radius: theme.metrics.island_radius.into(),
        },
        ..container::Style::default()
    }
}
