//! Left zone: logo, desktop pills and the focused window title.

use iced::widget::{Row, container, text};
use iced::{Alignment, Background, Color, Element, Length};

use crate::app::{App, Message};
use crate::model::desktops::{DesktopState, DesktopView};
use crate::model::feed::FeedState;
use crate::theme::{FontKind, Theme};
use crate::util::text::truncate_at_chars;
use crate::widgets::icon::{self, ARCH};
use crate::widgets::pill;

/// Everything the left zone renders for one feed snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct LeftModel {
    pub desktops: Vec<DesktopView>,
    pub title: Option<String>,
    pub offline: bool,
}

impl LeftModel {
    pub fn from(state: &DesktopState, feed: &FeedState, max_chars: usize) -> Self {
        Self {
            desktops: state.views.clone(),
            title: state
                .title
                .as_deref()
                .filter(|title| !title.is_empty() && max_chars > 0)
                .map(|title| truncate_at_chars(title, max_chars).into_owned()),
            offline: matches!(feed, FeedState::Offline),
        }
    }
}

pub fn view(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let model = LeftModel::from(
        &app.desktop_state,
        &app.feed,
        app.cfg.desktops.max_title_chars,
    );
    let spacing = u32::from((theme.metrics.bar_padding as u16) / 2);
    let size = theme.text_size(theme.text.size);

    let mut zone = Row::new()
        .align_y(Alignment::Center)
        .spacing(spacing)
        .push(icon::icon(ARCH, 16.0, theme.palette.accent))
        .push(divider(theme.palette.border));

    if model.offline {
        zone = zone.push(
            text("no driftwm")
                .size(size)
                .font(theme.font(FontKind::Text))
                .color(theme.palette.muted),
        );
    } else if !model.desktops.is_empty() {
        let mut pills = Row::new().align_y(Alignment::Center).spacing(spacing);
        for desktop in &model.desktops {
            pills = pills.push(desktop_pill(desktop, &app.cfg.desktops.show, theme));
        }
        zone = zone.push(pills);
    }

    if let Some(title) = &model.title {
        zone = zone.push(divider(theme.palette.border)).push(
            text(title.clone())
                .size(size)
                .font(theme.font(FontKind::Title))
                .color(theme.palette.fg),
        );
    }

    zone.into()
}

fn desktop_pill<'a>(desktop: &DesktopView, show: &str, theme: &Theme) -> Element<'a, Message> {
    let color = if desktop.active {
        theme.palette.accent
    } else if desktop.occupied > 0 {
        Color {
            a: 0.85,
            ..theme.palette.fg
        }
    } else {
        theme.palette.muted
    };
    let size = theme.text_size(theme.text.size);

    let mut content = Row::new().align_y(Alignment::Center).spacing(4).push(
        text(desktop.label.clone())
            .size(size)
            .font(theme.font(FontKind::Text))
            .color(color),
    );
    match show {
        "count" => {
            content = content.push(
                text(format!("·{}", desktop.occupied))
                    .size(size)
                    .font(theme.font(FontKind::Number))
                    .color(color),
            );
        }
        "dots" => {
            for _ in 0..desktop.occupied.min(3) {
                content = content.push(text("•").size(theme.text_size(9.0)).color(color));
            }
        }
        "icons" => {
            for app in desktop.apps.iter().take(4) {
                content = content.push(match icon::app_icon(app) {
                    Some(bytes) => icon::icon(bytes, 10.0, color),
                    None => text("•").size(theme.text_size(9.0)).color(color).into(),
                });
            }
        }
        _ => {}
    }

    pill(
        content,
        desktop.active,
        Some(Message::DesktopPressed(desktop.index)),
        theme,
        theme.bar_radius(),
    )
}

fn divider<'a, M: 'a>(color: Color) -> Element<'a, M> {
    container(text(""))
        .width(Length::Fixed(1.0))
        .height(Length::Fixed(16.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(color)),
            ..container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(index: usize, label: &str, active: bool, occupied: usize) -> DesktopView {
        DesktopView {
            index,
            label: label.to_owned(),
            active,
            occupied,
            apps: Vec::new(),
        }
    }

    #[test]
    fn left_model_truncates_title_and_flags_offline() {
        let st = DesktopState {
            active: Some(0),
            views: vec![view(0, "1", true, 2)],
            title: Some("x".repeat(100)),
            focused_app: Some("kitty".into()),
        };
        let m = LeftModel::from(&st, &FeedState::Offline, 20);
        assert!(m.offline);
        let title = m.title.as_deref().unwrap();
        assert!(title.chars().count() <= 20);
        assert!(title.ends_with('…'));
        assert_eq!(m.desktops.len(), 1);
    }

    #[test]
    fn left_model_keeps_short_title_and_live_flag() {
        let st = DesktopState {
            active: None,
            views: Vec::new(),
            title: Some("vim".to_owned()),
            focused_app: None,
        };
        let m = LeftModel::from(&st, &FeedState::Live(Default::default()), 20);
        assert!(!m.offline);
        assert_eq!(m.title.as_deref(), Some("vim"));
    }

    #[test]
    fn left_model_drops_empty_title_and_zero_width() {
        let empty = DesktopState {
            active: None,
            views: Vec::new(),
            title: Some(String::new()),
            focused_app: None,
        };
        assert_eq!(
            LeftModel::from(&empty, &FeedState::Live(Default::default()), 20).title,
            None
        );

        let titled = DesktopState {
            title: Some("vim".to_owned()),
            ..empty
        };
        assert_eq!(
            LeftModel::from(&titled, &FeedState::Live(Default::default()), 0).title,
            None
        );
    }
}
