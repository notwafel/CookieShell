//! Percentage ring: a circular track plus an arc, drawn on a canvas.

use std::f32::consts::{FRAC_PI_2, TAU};

use iced::widget::{canvas, column, text};
use iced::{Alignment, Color, Element, Length, Radians, Rectangle, Renderer, mouse};

use crate::theme::Theme;

const RING_SIZE: f32 = 76.0;
const STROKE: f32 = 7.0;

/// A ring with `percent` filled, plus a label and a value below it.
///
/// `percent` is `None` when the reading is unavailable: only the track is
/// drawn and the caller passes `—` as `sub`.
pub fn ring<'a, M: 'a>(
    percent: Option<f32>,
    label: impl Into<String>,
    sub: impl Into<String>,
    theme: &Theme,
) -> Element<'a, M> {
    let program = Ring {
        percent: percent.map(|percent| percent.clamp(0.0, 100.0)),
        accent: theme.palette.accent,
        track: theme.palette.border,
    };
    let face = canvas::Canvas::new(program)
        .width(Length::Fixed(RING_SIZE))
        .height(Length::Fixed(RING_SIZE));

    column![
        face,
        text(label.into())
            .size(theme.text.size - 2.0)
            .color(theme.palette.fg),
        text(sub.into())
            .size(theme.text.size - 2.0)
            .color(theme.palette.muted),
    ]
    .align_x(Alignment::Center)
    .spacing(2)
    .into()
}

/// Clockwise sweep for a 0–100 reading.
fn sweep(percent: f32) -> f32 {
    percent.clamp(0.0, 100.0) / 100.0 * TAU
}

struct Ring {
    percent: Option<f32>,
    accent: Color,
    track: Color,
}

impl<M> canvas::Program<M> for Ring {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let center = frame.center();
        let radius = (bounds.width.min(bounds.height) - STROKE) / 2.0;
        let track = canvas::Path::circle(center, radius);
        frame.stroke(
            &track,
            canvas::Stroke::default()
                .with_color(self.track)
                .with_width(STROKE),
        );

        if let Some(percent) = self.percent {
            let sweep = sweep(percent);
            if sweep > 0.0 {
                let start = Radians(-FRAC_PI_2);
                let arc = canvas::Path::new(|builder| {
                    builder.arc(canvas::path::Arc {
                        center,
                        radius,
                        start_angle: start,
                        end_angle: Radians(start.0 + sweep),
                    });
                });
                frame.stroke(
                    &arc,
                    canvas::Stroke::default()
                        .with_color(self.accent)
                        .with_width(STROKE)
                        .with_line_cap(canvas::LineCap::Round),
                );
            }
        }

        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_maps_percent_to_a_clockwise_angle() {
        assert_eq!(sweep(0.0), 0.0);
        assert!((sweep(50.0) - std::f32::consts::PI).abs() < 0.001);
        assert!((sweep(100.0) - TAU).abs() < 0.001);
        assert_eq!(sweep(-5.0), 0.0);
        assert!((sweep(150.0) - TAU).abs() < 0.001);
    }
}
