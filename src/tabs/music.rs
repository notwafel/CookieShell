//! Music tab: artwork, track facts, progress bar and player controls.

use iced::widget::button::Status;
use iced::widget::{Space, button, column, container, image, row, scrollable, stack, text};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length};

use crate::app::{App, Message};
use crate::services::ServiceState;
use crate::services::mpris::{Command, Playback, PlayerState};
use crate::theme::Theme;
use crate::util::text::{human_duration, truncate_at_chars};
use crate::widgets::{icon, pill, shape_view, slider, wave};

const ART: f32 = 96.0;
/// Shape margin inside the artwork footprint, so the row height stays at `ART`.
const ART_MARGIN: f32 = 7.0;
const DASH: &str = "—";

/// Music tab body; nothing player-related renders without a player.
pub fn view(app: &App) -> Element<'_, Message> {
    let ServiceState::Ready(player) = &app.music else {
        return container(column![])
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    };
    let theme = &app.theme;

    let header = row![art(player, theme), info(player, theme), lyrics(app, theme)]
        .spacing(12)
        .align_y(Alignment::Start);
    let body = column![
        header,
        progress(player, app.music_seek_preview, theme),
        controls(player, theme)
    ]
    .spacing(14);

    container(scrollable(body))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Artwork on the configured shape, kept inside the 96 px footprint.
fn art<'a>(player: &PlayerState, theme: &Theme) -> Element<'a, Message> {
    let inner = ART - ART_MARGIN * 2.0;
    let content: Element<'a, Message> = match &player.art {
        Some(handle) => image(handle.clone())
            .width(inner)
            .height(inner)
            .content_fit(ContentFit::Cover)
            .into(),
        None => container(Space::new()).width(inner).height(inner).into(),
    };
    let surface = theme.palette.bg;

    let artwork = container(content)
        .width(inner)
        .height(inner)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(surface)),
            border: Border {
                radius: 12.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    let background = shape_view(
        theme.shape,
        ART,
        Color {
            a: 0.12,
            ..theme.palette.accent
        },
    );

    stack![background, container(artwork).center_x(ART).center_y(ART)].into()
}

fn info<'a>(player: &PlayerState, theme: &Theme) -> Element<'a, Message> {
    column![
        text(truncate_at_chars(&player.title, 34).into_owned())
            .size(theme.text.size + 3.0)
            .color(theme.palette.fg),
        text(truncate_at_chars(&player.artist, 40).into_owned())
            .size(theme.text.size)
            .color(theme.palette.muted),
        text(truncate_at_chars(&player.album, 40).into_owned())
            .size(theme.text.size - 2.0)
            .color(theme.palette.muted),
    ]
    .spacing(4)
    .width(Length::Fill)
    .into()
}

/// Lyrics shortcut; hidden when the module is disabled.
fn lyrics<'a>(app: &App, theme: &Theme) -> Element<'a, Message> {
    if app.cfg.modules.music.lyrics {
        pill(
            text("Lyrics").size(theme.text.size),
            app.panel.lyrics,
            Some(Message::LyricsToggle),
            theme,
            theme.window_style.corner_radius,
        )
    } else {
        container(text("")).into()
    }
}

fn progress<'a>(player: &PlayerState, preview: Option<f32>, theme: &Theme) -> Element<'a, Message> {
    let elapsed = human_duration(player.position_ms / 1000);
    let total = player
        .length_ms
        .map(|length| human_duration(length / 1000))
        .unwrap_or_else(|| DASH.to_owned());
    let value = preview.map_or_else(
        || progress_percent(player.position_ms, player.length_ms),
        |fraction| (fraction.clamp(0.0, 1.0) * 100.0).round() as u8,
    );
    let on_drag = |value: u8| Message::MusicSeekPreview(f32::from(value) / 100.0);
    let on_release = |value: u8| Message::MusicSeek(f32::from(value) / 100.0);
    let bar = if theme.wavy_progress {
        wave::progress(value, theme, on_drag, on_release)
    } else {
        slider::slider(value, on_drag, on_release, theme)
    };

    row![
        text(elapsed)
            .size(theme.text.size - 1.0)
            .color(theme.palette.muted),
        container(bar).width(Length::Fill),
        text(total)
            .size(theme.text.size - 1.0)
            .color(theme.palette.muted),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn controls<'a>(player: &PlayerState, theme: &Theme) -> Element<'a, Message> {
    let play_icon = if player.status == Playback::Playing {
        icon::PAUSE
    } else {
        icon::PLAY
    };
    let controls = row![
        control(
            icon::SKIP_BACK,
            player.can_go_previous,
            Message::MusicAction(Command::Previous),
            theme,
        ),
        control(
            play_icon,
            true,
            Message::MusicAction(Command::PlayPause),
            theme,
        ),
        control(
            icon::SKIP_FORWARD,
            player.can_go_next,
            Message::MusicAction(Command::Next),
            theme,
        ),
    ]
    .spacing(18)
    .align_y(Alignment::Center);

    container(controls)
        .width(Length::Fill)
        .center_x(Length::Fill)
        .into()
}

fn control<'a>(
    bytes: &'static [u8],
    enabled: bool,
    on_press: Message,
    theme: &Theme,
) -> Element<'a, Message> {
    let color = if enabled {
        theme.palette.fg
    } else {
        theme.palette.muted
    };
    let hover = Color {
        a: 0.10,
        ..theme.palette.fg
    };

    button(icon::icon(bytes, 22.0, color))
        .padding([6, 10])
        .on_press_maybe(enabled.then_some(on_press))
        .style(move |_theme, status| button::Style {
            background: matches!(status, Status::Hovered | Status::Pressed)
                .then_some(Background::Color(hover)),
            text_color: color,
            border: Border::default().rounded(8),
            ..button::Style::default()
        })
        .into()
}

/// Progress in whole percent, never past the track end.
fn progress_percent(position_ms: u64, length_ms: Option<u64>) -> u8 {
    match length_ms {
        Some(length) if length > 0 => {
            ((u128::from(position_ms.min(length)) * 100 / u128::from(length)) as u8).min(100)
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn player(status: Playback) -> PlayerState {
        PlayerState {
            status,
            title: "Song".to_owned(),
            artist: "Band".to_owned(),
            album: "Record".to_owned(),
            art_url: None,
            art: None,
            position_ms: 30_000,
            length_ms: Some(120_000),
            can_go_next: true,
            can_go_previous: false,
        }
    }

    #[test]
    fn progress_is_a_whole_percent_of_the_track() {
        assert_eq!(progress_percent(30_000, Some(120_000)), 25);
        assert_eq!(progress_percent(0, Some(120_000)), 0);
        assert_eq!(progress_percent(120_000, Some(120_000)), 100);
        assert_eq!(progress_percent(240_000, Some(120_000)), 100);
        assert_eq!(progress_percent(30_000, None), 0);
        assert_eq!(progress_percent(30_000, Some(0)), 0);
    }

    #[test]
    fn view_builds_with_and_without_a_player() {
        let mut app = App::new(Config::default());
        let _ = view(&app);
        app.music = ServiceState::Ready(player(Playback::Playing));
        let _ = view(&app);
        app.music = ServiceState::Ready(player(Playback::Paused));
        let _ = view(&app);
    }
}
