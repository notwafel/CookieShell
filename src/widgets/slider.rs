//! Volume slider: a track, its filled part and a knob, drawn on a canvas.

use iced::widget::canvas::{self, Canvas, Frame, Geometry, LineCap, Path, Stroke};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, mouse};

use crate::theme::Theme;

/// Knob radius in logical pixels.
const KNOB: f32 = 6.0;
/// Track thickness in logical pixels.
const TRACK: f32 = 4.0;

/// A 0–100 slider; `on_drag` fires while moving, `on_release` on button up.
///
/// A press reports the clicked value through `on_drag`, so a plain click is
/// previewed and then committed by `on_release`.
pub fn slider<'a, M: 'a>(
    value: u8,
    on_drag: impl Fn(u8) -> M + 'a,
    on_release: impl Fn(u8) -> M + 'a,
    theme: &Theme,
) -> Element<'a, M> {
    Canvas::new(Slider {
        value: value.min(100),
        accent: theme.palette.accent,
        track: theme.palette.border,
        knob: theme.palette.fg,
        on_drag: Box::new(on_drag),
        on_release: Box::new(on_release),
    })
    .width(Length::Fill)
    .height(Length::Fixed(36.0))
    .into()
}

/// Value under `x` for a track of `width`.
fn value_at(x: f32, width: f32) -> u8 {
    let span = width - 2.0 * KNOB;
    if span <= 0.0 {
        return 0;
    }
    (((x - KNOB) / span).clamp(0.0, 1.0) * 100.0).round() as u8
}

struct Slider<'a, M> {
    value: u8,
    accent: Color,
    track: Color,
    knob: Color,
    on_drag: Box<dyn Fn(u8) -> M + 'a>,
    on_release: Box<dyn Fn(u8) -> M + 'a>,
}

#[derive(Debug, Default)]
struct State {
    dragging: bool,
    /// Last x inside the track; a release outside still commits this value.
    last_x: Option<f32>,
}

/// Value to commit on release: the last known x, clamped, or the drawn value.
fn release_value(last_x: Option<f32>, width: f32, current: u8) -> u8 {
    last_x.map_or(current, |x| value_at(x, width))
}

impl<'a, M> canvas::Program<M> for Slider<'a, M> {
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
                let value = release_value(state.last_x.take(), bounds.width, self.value);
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
        let y = bounds.height / 2.0;
        let start = Point::new(KNOB, y);
        let end = Point::new(bounds.width - KNOB, y);
        let knob = Point::new(
            start.x + (end.x - start.x) * f32::from(self.value) / 100.0,
            y,
        );

        frame.stroke(
            &Path::line(start, end),
            Stroke::default()
                .with_color(self.track)
                .with_width(TRACK)
                .with_line_cap(LineCap::Round),
        );
        if knob.x > start.x {
            frame.stroke(
                &Path::line(start, knob),
                Stroke::default()
                    .with_color(self.accent)
                    .with_width(TRACK)
                    .with_line_cap(LineCap::Round),
            );
        }
        frame.fill(&Path::circle(knob, KNOB), self.knob);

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
    fn maps_the_track_to_zero_to_one_hundred() {
        assert_eq!(value_at(0.0, 256.0), 0);
        assert_eq!(value_at(256.0, 256.0), 100);
        assert_eq!(value_at(128.0, 256.0), 50);
        assert_eq!(value_at(-10.0, 256.0), 0);
        assert_eq!(value_at(300.0, 256.0), 100);
    }

    #[test]
    fn degenerate_width_is_zero() {
        assert_eq!(value_at(5.0, 2.0 * KNOB), 0);
    }

    #[test]
    fn release_outside_uses_the_last_known_x() {
        assert_eq!(release_value(Some(-20.0), 256.0, 40), 0);
        assert_eq!(release_value(Some(400.0), 256.0, 40), 100);
        assert_eq!(release_value(None, 256.0, 40), 40);
    }
}
