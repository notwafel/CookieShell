//! Lyrics mode: three synced lines scrolled by a spring.

use iced::widget::button::Status;
use iced::widget::{button, column, container, row, text};
use iced::{Alignment, Border, Color, Element, Length, Padding};

use crate::app::{App, Message};
use crate::model::lyrics::LyricsState;
use crate::services::ServiceState;
use crate::services::lyrics;
use crate::theme::Theme;
use crate::util::lrc::LrcLine;
use crate::util::text::truncate_at_chars;
use crate::widgets::icon;

const TOP: f32 = 14.0;
const GAP: f32 = 4.0;

/// Lyrics body: a header with the track title and a back arrow, then three
/// lines or the reason there are none.
pub fn view(app: &App) -> Element<'_, Message> {
    let theme = &app.theme;
    let body = match &app.music {
        ServiceState::Unavailable(_) => message("No track", theme),
        ServiceState::Ready(player) if player.title.trim().is_empty() => message("No track", theme),
        // Lines loaded for another track are not shown while the poll catches up.
        ServiceState::Ready(player)
            if !app
                .lyrics
                .is_for(&lyrics::Request::for_player(player).key()) =>
        {
            message("…", theme)
        }
        ServiceState::Ready(_) if app.lyrics.error => message("No synced lyrics", theme),
        ServiceState::Ready(_) if app.lyrics.lines.is_empty() => message("…", theme),
        ServiceState::Ready(_) => lines(&app.lyrics, theme),
    };

    container(column![header(app, theme), body].spacing(6))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn header<'a>(app: &App, theme: &'a Theme) -> Element<'a, Message> {
    let title = match &app.music {
        ServiceState::Ready(player) => truncate_at_chars(&player.title, 48).into_owned(),
        ServiceState::Unavailable(_) => String::new(),
    };
    let muted = theme.palette.muted;
    let back = button(icon::icon(icon::CHEVRON_LEFT, 16.0, muted))
        .padding([2, 4])
        .on_press(Message::LyricsToggle)
        .style(move |_theme, status| button::Style {
            background: matches!(status, Status::Hovered | Status::Pressed)
                .then_some(iced::Background::Color(Color { a: 0.08, ..muted })),
            text_color: muted,
            border: Border::default().rounded(6),
            ..button::Style::default()
        });

    row![back, text(title).size(theme.text.size - 1.0).color(muted),]
        .spacing(6)
        .align_y(Alignment::Center)
        .into()
}

/// Previous, current and next line; the current one is larger and accented.
fn lines<'a>(state: &'a LyricsState, theme: &'a Theme) -> Element<'a, Message> {
    let active = state.active;
    let previous = active
        .and_then(|index| index.checked_sub(1))
        .and_then(|index| state.lines.get(index));
    let current = active.and_then(|index| state.lines.get(index));
    let next = match active {
        Some(index) => state.lines.get(index + 1),
        None => state.lines.first(),
    };

    // Row heights follow the font size so a large `bar.font_size` is not clipped.
    let prev_h = theme.text.size * 1.5;
    let cur_h = theme.text.size * 2.1;

    // `shift` is negative while the spring catches up, so the block starts one
    // line lower and slides up into place.
    let top = (TOP - state.shift() * (cur_h + GAP)).max(0.0);
    let content = column![
        line(
            previous,
            prev_h,
            theme.text.size - 1.0,
            theme.palette.muted,
            false,
            theme
        ),
        line(
            current,
            cur_h,
            theme.text.size + 3.0,
            theme.palette.accent,
            current.is_some(),
            theme
        ),
        line(
            next,
            prev_h,
            theme.text.size - 1.0,
            theme.palette.muted,
            false,
            theme
        ),
    ]
    .spacing(GAP);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top,
            ..Padding::default()
        })
        .clip(true)
        .into()
}

fn line<'a>(
    line: Option<&'a LrcLine>,
    height: f32,
    size: f32,
    color: Color,
    bordered: bool,
    theme: &Theme,
) -> Element<'a, Message> {
    let label = line
        .map(|line| truncate_at_chars(&line.text, 72).into_owned())
        .unwrap_or_default();
    let content = container(text(label).size(size).color(color))
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .center_x(Length::Fill)
        .center_y(Length::Fixed(height));

    if !bordered {
        return content.into();
    }
    let accent = theme.palette.accent;
    content
        .style(move |_| container::Style {
            border: Border {
                color: Color { a: 0.30, ..accent },
                width: 1.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn message<'a>(label: &'a str, theme: &Theme) -> Element<'a, Message> {
    container(text(label).size(theme.text.size).color(theme.palette.muted))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::services::mpris::{Playback, PlayerState};

    fn player() -> ServiceState<PlayerState> {
        ServiceState::Ready(PlayerState {
            status: Playback::Playing,
            title: "Song".to_owned(),
            artist: "Band".to_owned(),
            album: "Record".to_owned(),
            art_url: None,
            art: None,
            position_ms: 2_000,
            length_ms: Some(180_000),
            can_go_next: true,
            can_go_previous: true,
        })
    }

    #[test]
    fn builds_without_a_track() {
        let app = App::new(Config::default());
        let _ = view(&app);
    }

    #[test]
    fn builds_with_lines_and_with_an_error() {
        let mut app = App::new(Config::default());
        app.music = player();
        app.lyrics.set_lines(
            crate::util::lrc::parse_lrc("[00:01.00]one\n[00:02.00]two\n[00:03.00]three"),
            2_000,
            0,
        );
        let _ = view(&app);
        app.lyrics.fail();
        let _ = view(&app);
    }

    #[test]
    fn builds_before_the_first_line() {
        let mut app = App::new(Config::default());
        app.music = player();
        app.lyrics
            .set_lines(crate::util::lrc::parse_lrc("[00:10.00]later"), 0, 0);
        assert_eq!(app.lyrics.active, None);
        let _ = view(&app);
    }
}
