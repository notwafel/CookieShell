//! Wavy progress bar: a sine wave clipped to the played part, drawn on a canvas.

use std::f32::consts::TAU;

use iced::widget::canvas::{self, Canvas, Frame, Geometry, LineCap, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, mouse};

use crate::theme::Theme;

/// Height of the progress row, matching the slider it replaces.
const HEIGHT: f32 = 36.0;
/// Horizontal distance between two wave samples.
const STEP: f32 = 2.0;
/// One full sine period in logical pixels.
const PERIOD: f32 = 24.0;

/// A draggable 0–100 wavy progress bar; `on_drag` fires while moving,
/// `on_release` on button up.
pub fn progress<'a, M: 'a>(
    value: u8,
    theme: &Theme,
    on_drag: impl Fn(u8) -> M + 'a,
    on_release: impl Fn(u8) -> M + 'a,
) -> Element<'a, M> {
    Canvas::new(Wave {
        value: value.min(100),
        accent: theme.palette.accent,
        track: theme.palette.border,
        thickness: theme.progress_thickness,
        on_drag: Box::new(on_drag),
        on_release: Box::new(on_release),
    })
    .width(Length::Fill)
    .height(Length::Fixed(HEIGHT))
    .into()
}

/// Wave samples across the filled part; empty for a zero value or size.
fn wave_points(width: f32, height: f32, value: u8, thickness: f32) -> Vec<Point> {
    let filled = width * f32::from(value.min(100)) / 100.0;
    if width.is_nan() || height.is_nan() || width <= 0.0 || height <= 0.0 || filled <= 0.0 {
        return Vec::new();
    }
    let amplitude = ((height - thickness) / 2.0).max(1.0);
    let count = (filled / STEP).ceil() as usize + 1;
    (0..count)
        .map(|index| {
            let x = (index as f32 * STEP).min(filled);
            let y = height / 2.0 + amplitude * (x / PERIOD * TAU).sin();
            Point::new(x, y)
        })
        .collect()
}

/// Value under `x` for a bar of `width`.
fn value_at(x: f32, width: f32) -> u8 {
    if width.is_nan() || width <= 0.0 {
        return 0;
    }
    ((x / width).clamp(0.0, 1.0) * 100.0).round() as u8
}

struct Wave<'a, M> {
    value: u8,
    accent: Color,
    track: Color,
    thickness: f32,
    on_drag: Box<dyn Fn(u8) -> M + 'a>,
    on_release: Box<dyn Fn(u8) -> M + 'a>,
}

#[derive(Debug, Default)]
struct State {
    dragging: bool,
    /// Last x inside the bar; a release outside still commits this value.
    last_x: Option<f32>,
}

impl<'a, M> canvas::Program<M> for Wave<'a, M> {
    type State = State;

    fn update(
        &self,
        state: &mut State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<M>> {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let point = cursor.position_in(bounds)?;
                state.dragging = true;
                state.last_x = Some(point.x);
                let value = value_at(point.x, bounds.width);
                Some(canvas::Action::publish((self.on_drag)(value)).and_capture())
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { .. }) if state.dragging => {
                let point = cursor.position_in(bounds)?;
                state.last_x = Some(point.x);
                let value = value_at(point.x, bounds.width);
                Some(canvas::Action::publish((self.on_drag)(value)).and_capture())
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                if state.dragging =>
            {
                state.dragging = false;
                let value = state
                    .last_x
                    .take()
                    .map_or(self.value, |x| value_at(x, bounds.width));
                Some(canvas::Action::publish((self.on_release)(value)).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &State,
        renderer: &Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let middle = bounds.height / 2.0;
        frame.stroke(
            &Path::line(Point::new(0.0, middle), Point::new(bounds.width, middle)),
            Stroke::default()
                .with_color(self.track)
                .with_width(self.thickness)
                .with_line_cap(LineCap::Round),
        );

        let points = wave_points(bounds.width, bounds.height, self.value, self.thickness);
        if points.len() > 1 {
            let path = Path::new(|builder| {
                let mut points = points.iter();
                if let Some(first) = points.next() {
                    builder.move_to(*first);
                    for point in points {
                        builder.line_to(*point);
                    }
                }
            });
            frame.stroke(
                &path,
                Stroke::default()
                    .with_color(self.accent)
                    .with_width(self.thickness)
                    .with_line_cap(LineCap::Round),
            );
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_path_grows_with_the_value() {
        let none = wave_points(200.0, 36.0, 0, 4.0);
        let half = wave_points(200.0, 36.0, 50, 4.0);
        let full = wave_points(200.0, 36.0, 100, 4.0);
        assert!(none.is_empty());
        assert!(!half.is_empty());
        assert!(full.len() > half.len());
    }

    #[test]
    fn zero_width_draws_nothing_without_panicking() {
        assert!(wave_points(0.0, 36.0, 50, 4.0).is_empty());
        assert!(wave_points(200.0, 0.0, 50, 4.0).is_empty());
        assert!(wave_points(-10.0, 36.0, 50, 4.0).is_empty());
    }

    #[test]
    fn values_above_one_hundred_clamp() {
        assert_eq!(
            wave_points(200.0, 36.0, 150, 4.0).len(),
            wave_points(200.0, 36.0, 100, 4.0).len()
        );
    }

    #[test]
    fn value_at_maps_the_full_width_to_zero_to_one_hundred() {
        assert_eq!(value_at(0.0, 200.0), 0);
        assert_eq!(value_at(200.0, 200.0), 100);
        assert_eq!(value_at(100.0, 200.0), 50);
        assert_eq!(value_at(50.0, 0.0), 0);
    }
}
