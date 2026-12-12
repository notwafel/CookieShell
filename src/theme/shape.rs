//! Shape library shared by the shell and the settings app.
//!
//! Every outline is built on a unit disk and scaled into a square canvas with
//! a 2 px margin, so the same geometry draws avatars, weather icons and
//! artwork at any size.

use std::f32::consts::{FRAC_PI_2, TAU};

use iced::Point;
use iced::widget::canvas::{self, Path};

mod geometry;

macro_rules! shapes {
    ($($(#[$meta:meta])* $variant:ident => $name:literal),+ $(,)?) => {
        /// A shape the shell can draw.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        pub enum Shape {
            $($(#[$meta])* $variant),+
        }

        impl Shape {
            /// Every shape, in library order.
            pub const ALL: &'static [Shape] = &[$(Shape::$variant),+];

            /// Name stored in `[appearance.shapes]`.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $name),+
                }
            }
        }
    };
}

shapes! {
    Circle => "circle",
    Square => "square",
    Slanted => "slanted",
    Arch => "arch",
    Fan => "fan",
    Arrow => "arrow",
    Semicircle => "semicircle",
    Oval => "oval",
    Pill => "pill",
    Triangle => "triangle",
    Diamond => "diamond",
    Clamshell => "clamshell",
    Pentagon => "pentagon",
    Hexagon => "hexagon",
    Gem => "gem",
    Sun => "sun",
    VerySunny => "very sunny",
    Cookie4 => "cookie 4",
    Cookie6 => "cookie 6",
    Cookie7 => "cookie 7",
    Cookie9 => "cookie 9",
    Cookie12 => "cookie 12",
    Ghostish => "ghostish",
    Clover => "clover",
    Clover8 => "clover 8",
    Burst => "burst",
    SoftBurst => "soft burst",
    Boom => "boom",
    SoftBoom => "soft boom",
    #[default]
    Flower => "flower",
    Puffy => "puffy",
    PuffyDiamond => "puffy diamond",
    PixelCircle => "pixel circle",
    PixelTriangle => "pixel triangle",
    Bun => "bun",
    Heart => "heart",
}

/// Resolve a configured name; unknown names fall back to [`Shape::Flower`].
pub fn from_name(name: &str) -> Shape {
    let wanted = normalize(name);
    Shape::ALL
        .iter()
        .copied()
        .find(|shape| normalize(shape.name()) == wanted)
        .unwrap_or_default()
}

fn normalize(name: &str) -> String {
    name.chars()
        .filter(|character| !character.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Clamp the corner multiplier to `0.5..=2.0`; a non-finite value becomes 1.
pub fn corner_scale(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.5, 2.0)
    } else {
        1.0
    }
}

/// A unit-space outline; `1.0` sits on the 2 px canvas margin.
type Unit = Vec<Point>;

/// Smooth lobed outline on the unit disk; `depth` is the lobe height.
pub fn lobes(n: u32, depth: f32) -> Unit {
    let steps = (n as usize * 30).max(60);
    let n = n.max(1) as f32;
    let scale = 1.0 / (1.0 + depth);
    (0..steps)
        .map(|index| {
            let angle = -FRAC_PI_2 + index as f32 / steps as f32 * TAU;
            let radius = scale * (1.0 + depth * (n * angle).cos());
            Point::new(radius * angle.cos(), radius * angle.sin())
        })
        .collect()
}

/// Sharp star with `n` tips, alternating a unit radius and `1 - depth`.
pub fn spikes(n: u32, depth: f32) -> Unit {
    let count = n.max(1) as usize * 2;
    (0..count)
        .map(|index| {
            let angle = -FRAC_PI_2 + index as f32 / count as f32 * TAU;
            let radius = if index % 2 == 0 { 1.0 } else { 1.0 - depth };
            Point::new(radius * angle.cos(), radius * angle.sin())
        })
        .collect()
}

impl Shape {
    /// Closed canvas path for the outline.
    pub fn path(self, size: f32) -> Path {
        let points = self.points(size);
        Path::new(|builder| {
            let mut points = points.iter();
            if let Some(first) = points.next() {
                builder.move_to(*first);
                for point in points {
                    builder.line_to(*point);
                }
                builder.close();
            }
        })
    }

    /// Fill the shape into a canvas frame.
    pub fn draw(self, frame: &mut canvas::Frame, size: f32, color: iced::Color) {
        frame.fill(&self.path(size), color);
    }
}

#[cfg(test)]
#[path = "shape/tests.rs"]
mod tests;
