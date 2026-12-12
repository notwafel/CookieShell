//! A configured [`Shape`] drawn in a canvas, with its outline cached.

use std::cell::Cell;

use iced::widget::canvas::{self, Canvas, Geometry};
use iced::{Color, Element, Length, Rectangle, Renderer, Vector, mouse};

use crate::theme::shape::Shape;

/// A shape drawn in a square canvas; the outline is cached per widget.
pub fn shape_view<'a, M: 'a>(shape: Shape, size: f32, color: Color) -> Element<'a, M> {
    Canvas::new(ShapeCanvas { shape, color })
        .width(size)
        .height(size)
        .into()
}

/// A shape filling a row of `height`; used as a stack layer behind text.
pub fn shape_fill<'a, M: 'a>(shape: Shape, height: f32, color: Color) -> Element<'a, M> {
    Canvas::new(ShapeCanvas { shape, color })
        .width(Length::Fill)
        .height(Length::Fixed(height))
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
        let offset = Vector::new((bounds.width - size) / 2.0, (bounds.height - size) / 2.0);
        vec![state.cache.draw(renderer, bounds.size(), |frame| {
            frame.with_save(|frame| {
                frame.translate(offset);
                self.shape.draw(frame, size, self.color);
            });
        })]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_for_every_shape() {
        for shape in Shape::ALL {
            let _: Element<'_, ()> = shape_view(*shape, 24.0, Color::WHITE);
            let _: Element<'_, ()> = shape_fill(*shape, 24.0, Color::WHITE);
        }
    }
}
