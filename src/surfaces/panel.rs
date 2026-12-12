//! Expanded panel: tab pills over the selected tab body.

use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length};

use crate::app::{App, Message};
use crate::tabs::{self, Tab};
use crate::theme::FontKind;
use crate::widgets::pill;

pub fn view(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let mut tabs = row![].spacing(6).align_y(Alignment::Center);
    for name in &app.cfg.island.tabs {
        let Some(tab) = Tab::from_name(name) else {
            continue;
        };
        tabs = tabs.push(pill(
            text(tab.label())
                .size(theme.text_size(theme.text.size))
                .font(theme.font(FontKind::Text)),
            tab == app.panel.tab,
            Some(Message::IslandTab(tab)),
            theme,
            theme.window_style.corner_radius,
        ));
    }

    let inset = super::shadow_margin(theme);
    let gutter = iced::Padding::new(f32::from(inset)).top(0.0);
    let surface = container(column![tabs, tabs::view(app, app.panel.tab)].spacing(10))
        .padding(theme.metrics.bar_padding as u16)
        .width(Length::Fill)
        .height(Length::Fixed(f32::from(app.panel.height())))
        .style(move |_| {
            super::surface_style(
                theme,
                theme.window_style.shell_panels,
                super::SHADOW_MARGIN as f32,
            )
        });

    container(surface)
        .padding(gutter)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
