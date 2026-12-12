//! Components previews: progress indicators and buttons.

use iced::widget::canvas::{self, Canvas, Frame, Geometry, LineCap, Path, Stroke};
use iced::widget::{button, column, container, row, text};
use iced::{
    Alignment, Background, Border, Color, Element, Length, Point, Rectangle, Renderer, mouse,
};

use cookieshell::theme::Theme;
use cookieshell::widgets::icon;

use crate::app::Settings;
use crate::design;
use crate::message::Message;
use crate::widgets;

/// A card with a heading and its description.
pub(super) fn section<'a>(
    title: &'a str,
    description: &'a str,
    body: Element<'a, Message>,
    theme: &Theme,
) -> Element<'a, Message> {
    let header = column![
        text(title)
            .size(theme.text_size(16.0))
            .color(theme.palette.fg),
        text(description)
            .size(theme.text_size(12.0))
            .color(theme.palette.muted),
    ]
    .spacing(2);
    design::card(column![header, body].spacing(14), theme)
}

pub(super) fn progress<'a>(state: &'a Settings) -> Element<'a, Message> {
    let theme = &state.theme;
    let components = &state.config.appearance.components;
    let toggle = button(widgets::switch(
        components.wavy_progress,
        components.icons_in_switches,
        theme,
    ))
    .padding(0)
    .style(widgets::bare_button())
    .on_press(Message::WavyProgress(!components.wavy_progress));
    let toggle_row = row![
        column![
            text("Wavy progress")
                .size(theme.text_size(14.0))
                .color(theme.palette.fg),
            text("Off draws plain straight lines")
                .size(theme.text_size(11.0))
                .color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        toggle,
    ]
    .spacing(16)
    .align_y(Alignment::Center);
    let thickness_row = row![
        column![
            text("Thickness")
                .size(theme.text_size(14.0))
                .color(theme.palette.fg),
            text("Height of the Music progress line")
                .size(theme.text_size(11.0))
                .color(theme.palette.muted),
        ]
        .spacing(2)
        .width(Length::Fill),
        text(format!("{} px", components.progress_thickness))
            .size(theme.text_size(14.0))
            .color(theme.palette.fg),
        container(widgets::slider(
            1.0..=12.0,
            components.progress_thickness as f32,
            1.0,
            components.slider_thickness,
            Message::ProgressThickness,
            theme,
        ))
        .width(220),
    ]
    .spacing(16)
    .align_y(Alignment::Center);
    let preview = Canvas::new(ProgressPreview {
        wavy: components.wavy_progress,
        thickness: components.progress_thickness as f32,
        accent: theme.palette.accent,
        muted: theme.palette.muted,
        fg: theme.palette.fg,
    })
    .width(Length::Fill)
    .height(52);
    section(
        "Progress indicators",
        "Music and volume feedback",
        column![toggle_row, thickness_row, preview]
            .spacing(14)
            .into(),
        theme,
    )
}

/// A static slider at 60%, drawn with the configured thickness.
pub(super) fn volume_preview<'a>(thickness: f32, theme: &Theme) -> Element<'a, Message> {
    Canvas::new(VolumePreview {
        thickness,
        accent: theme.palette.accent,
        track: theme.palette.border,
        knob: theme.palette.fg,
    })
    .width(Length::Fill)
    .height(36)
    .into()
}

struct VolumePreview {
    thickness: f32,
    accent: Color,
    track: Color,
    knob: Color,
}

impl canvas::Program<Message> for VolumePreview {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let rail = widgets::rail_width(self.thickness);
        let radius = (7.0 * self.thickness).clamp(5.0, 14.0);
        let y = bounds.height / 2.0;
        let start = Point::new(radius, y);
        let end = Point::new((bounds.width - radius).max(start.x), y);
        let knob = Point::new(start.x + (end.x - start.x) * 0.6, y);
        frame.stroke(
            &Path::line(start, end),
            Stroke::default()
                .with_color(self.track)
                .with_width(rail)
                .with_line_cap(LineCap::Round),
        );
        frame.stroke(
            &Path::line(start, knob),
            Stroke::default()
                .with_color(self.accent)
                .with_width(rail)
                .with_line_cap(LineCap::Round),
        );
        frame.fill(&Path::circle(knob, radius), self.knob);
        vec![frame.into_geometry()]
    }
}

/// Three progress lines, straight or waved, at the configured thickness.
struct ProgressPreview {
    wavy: bool,
    thickness: f32,
    accent: Color,
    muted: Color,
    fg: Color,
}

impl canvas::Program<Message> for ProgressPreview {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let width = bounds.width.max(1.0);
        let colors = [self.accent, self.muted, self.fg];
        for (index, color) in colors.iter().enumerate() {
            let y = bounds.height * (index as f32 + 1.0) / 4.0;
            let path = Path::new(|builder| {
                const STEPS: usize = 48;
                for step in 0..=STEPS {
                    let x = width * step as f32 / STEPS as f32;
                    let wave = if self.wavy {
                        (x / width * std::f32::consts::TAU * 2.0).sin() * 4.0
                    } else {
                        0.0
                    };
                    let point = Point::new(x, y + wave);
                    if step == 0 {
                        builder.move_to(point);
                    } else {
                        builder.line_to(point);
                    }
                }
            });
            frame.stroke(
                &path,
                Stroke::default()
                    .with_color(*color)
                    .with_width(self.thickness)
                    .with_line_cap(LineCap::Round),
            );
        }
        vec![frame.into_geometry()]
    }
}

pub(super) fn buttons<'a>(theme: &'a Theme) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    let bg = theme.palette.bg;
    let danger = theme.palette.danger;
    let text_row = row![
        static_button("Filled", Some(accent), bg, None, theme),
        static_button(
            "Tonal",
            Some(design::alpha(accent, 0.2)),
            accent,
            None,
            theme
        ),
        static_button("Outlined", None, accent, Some(accent), theme),
        static_button("Text", None, accent, None, theme),
        static_button("Delete", Some(danger), bg, None, theme),
    ]
    .spacing(8);
    let icon_row = row![
        icon_button(icon::VOLUME, theme),
        icon_button(icon::PLAY, theme),
        icon_button(icon::PAUSE, theme),
    ]
    .spacing(8);
    section(
        "Buttons",
        "Five text styles and three icon buttons",
        column![text_row, icon_row].spacing(12).into(),
        theme,
    )
}

fn static_button<'a>(
    label: &'a str,
    fill: Option<Color>,
    text_color: Color,
    ring: Option<Color>,
    theme: &Theme,
) -> Element<'a, Message> {
    button(text(label).size(theme.text_size(12.0)).color(text_color))
        .padding([8, 14])
        .style(move |_iced, _status| button::Style {
            background: fill.map(Background::Color),
            text_color,
            border: Border {
                color: ring.unwrap_or(Color::TRANSPARENT),
                width: if ring.is_some() { 1.0 } else { 0.0 },
                radius: 10.0.into(),
            },
            ..button::Style::default()
        })
        .into()
}

fn icon_button<'a>(bytes: &'static [u8], theme: &Theme) -> Element<'a, Message> {
    let accent = theme.palette.accent;
    button(icon::icon(bytes, theme.text_size(16.0), accent))
        .padding(8)
        .style(move |_iced, _status| button::Style {
            background: Some(Background::Color(design::alpha(accent, 0.12))),
            border: Border {
                radius: 999.0.into(),
                ..Border::default()
            },
            ..button::Style::default()
        })
        .into()
}
