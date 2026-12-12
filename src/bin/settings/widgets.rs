//! Small shared widgets: switch, chip, shape canvas and a thickness-aware slider.

use std::cell::Cell;
use std::ops::RangeInclusive;

use iced::widget::canvas::{self, Canvas, Geometry};
use iced::widget::slider::{Handle, HandleShape, Rail, Style as SliderStyle};
use iced::widget::{button, container, row, slider as iced_slider, space, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Rectangle, Renderer, mouse};

use cookieshell::theme::Theme;
use cookieshell::theme::shape::Shape;

use crate::design;

/// Switch track size and knob diameter, in logical pixels.
const TRACK_WIDTH: f32 = 44.0;
const TRACK_HEIGHT: f32 = 24.0;
const KNOB: f32 = 18.0;

/// A track-and-knob switch, optionally with a check or cross on the knob.
pub fn switch<'a, M: 'a>(on: bool, icons: bool, theme: &Theme) -> Element<'a, M> {
    let accent = theme.palette.accent;
    let fg = theme.palette.fg;
    let track_color = if on { accent } else { design::alpha(fg, 0.16) };
    let knob_color = if on {
        theme.palette.bg
    } else {
        theme.palette.muted
    };
    let glyph = if !icons {
        ""
    } else if on {
        "✓"
    } else {
        "✕"
    };
    let glyph_color = if on { accent } else { theme.palette.bg };

    let knob = container(text(glyph).size(11.0).color(glyph_color))
        .width(KNOB)
        .height(KNOB)
        .center_x(KNOB)
        .center_y(KNOB)
        .style(move |_iced| container::Style {
            background: Some(Background::Color(knob_color)),
            border: Border {
                radius: (KNOB / 2.0).into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    let offset = if on { TRACK_WIDTH - KNOB - 3.0 } else { 3.0 };

    container(row![space().width(Length::Fixed(offset)), knob].align_y(Alignment::Center))
        .width(TRACK_WIDTH)
        .height(TRACK_HEIGHT)
        .style(move |_iced| container::Style {
            background: Some(Background::Color(track_color)),
            border: Border {
                radius: (TRACK_HEIGHT / 2.0).into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// A pill-shaped filter chip with a check when selected.
pub fn chip<'a, M: 'a>(label: &'a str, selected: bool, theme: &Theme) -> Element<'a, M> {
    let accent = theme.palette.accent;
    let fg = theme.palette.fg;
    let border = theme.palette.border;
    let background = if selected {
        design::alpha(accent, 0.18)
    } else {
        design::alpha(fg, 0.06)
    };
    let mut content =
        row![
            text(label)
                .size(theme.text_size(12.0))
                .color(if selected { accent } else { fg })
        ]
        .spacing(6)
        .align_y(Alignment::Center);
    if selected {
        content = content.push(text("✓").size(theme.text_size(11.0)).color(accent));
    }
    container(content)
        .padding([6, 12])
        .style(move |_iced| container::Style {
            background: Some(Background::Color(background)),
            border: Border {
                color: if selected { accent } else { border },
                width: 1.0,
                radius: 999.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// Rail width for a thickness multiplier; shared with the tests.
pub fn rail_width(thickness: f32) -> f32 {
    (4.0 * thickness).clamp(2.0, 12.0)
}

/// A slider whose rail and handle scale with `thickness`.
pub fn slider<'a, M: Clone + 'a>(
    range: RangeInclusive<f32>,
    value: f32,
    step: f32,
    thickness: f32,
    on_drag: impl Fn(f32) -> M + 'a,
    theme: &Theme,
) -> Element<'a, M> {
    let accent = theme.palette.accent;
    let track = theme.palette.border;
    let handle = theme.palette.fg;
    iced_slider(range, value, on_drag)
        .step(step)
        .width(Length::Fill)
        .style(slider_style(thickness, accent, track, handle))
        .into()
}

/// A muted slider for a control that is currently off; the caller ignores it.
pub fn disabled_slider<'a, M: Clone + 'a>(
    range: RangeInclusive<f32>,
    value: f32,
    step: f32,
    thickness: f32,
    on_drag: impl Fn(f32) -> M + 'a,
    theme: &Theme,
) -> Element<'a, M> {
    let muted = theme.palette.muted;
    let track = design::alpha(muted, 0.3);
    iced_slider(range, value, on_drag)
        .step(step)
        .width(Length::Fill)
        .style(slider_style(thickness, muted, track, muted))
        .into()
}

fn slider_style(
    thickness: f32,
    accent: Color,
    track: Color,
    handle: Color,
) -> impl Fn(&iced::Theme, iced::widget::slider::Status) -> SliderStyle {
    let rail = rail_width(thickness);
    let radius = (7.0 * thickness).clamp(5.0, 14.0);
    move |_iced, _status| SliderStyle {
        rail: Rail {
            backgrounds: (Background::Color(accent), Background::Color(track)),
            width: rail,
            border: Border {
                radius: (rail / 2.0).into(),
                ..Border::default()
            },
        },
        handle: Handle {
            shape: HandleShape::Circle { radius },
            background: Background::Color(handle),
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
        },
    }
}

/// A shape drawn in a square canvas; the outline is cached per widget.
pub fn shape_view<'a, M: 'a>(shape: Shape, size: f32, color: Color) -> Element<'a, M> {
    Canvas::new(ShapeCanvas { shape, color })
        .width(size)
        .height(size)
        .into()
}

struct ShapeCanvas {
    shape: Shape,
    color: Color,
}

#[derive(Default)]
struct ShapeState {
    cache: canvas::Cache,
    shape: Cell<Option<Shape>>,
    color: Cell<Option<Color>>,
}

impl<M> canvas::Program<M> for ShapeCanvas {
    type State = ShapeState;

    fn draw(
        &self,
        state: &ShapeState,
        renderer: &Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        if state.shape.get() != Some(self.shape) || state.color.get() != Some(self.color) {
            state.cache.clear();
            state.shape.set(Some(self.shape));
            state.color.set(Some(self.color));
        }
        let size = bounds.width.min(bounds.height);
        vec![state.cache.draw(renderer, bounds.size(), |frame| {
            self.shape.draw(frame, size, self.color);
        })]
    }
}

/// Transparent button style, for wrapping a drawn control.
pub fn bare_button() -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    |_iced, _status| button::Style {
        background: None,
        text_color: Color::TRANSPARENT,
        border: Border::default(),
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Message;
    use cookieshell::config::Config;
    use cookieshell::theme::Theme;

    fn theme() -> Theme {
        Theme::from_config(&Config::default())
    }

    #[test]
    fn switch_builds_in_both_states_with_and_without_icons() {
        let theme = theme();
        for on in [false, true] {
            for icons in [false, true] {
                let _: Element<'_, Message> = switch(on, icons, &theme);
            }
        }
    }

    #[test]
    fn chip_builds_selected_and_unselected() {
        let theme = theme();
        let _: Element<'_, Message> = chip("Music", true, &theme);
        let _: Element<'_, Message> = chip("Videos", false, &theme);
    }

    #[test]
    fn rail_width_follows_the_thickness() {
        assert_eq!(rail_width(0.5), 2.0);
        assert!((rail_width(0.9) - 3.6).abs() < 0.001);
        assert_eq!(rail_width(2.0), 8.0);
    }
}
