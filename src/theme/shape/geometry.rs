//! Unit-space geometry for every shape; `1.0` is the 2 px canvas margin.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use iced::Point;

use super::{Shape, Unit, lobes, spikes};

/// Rounded star: the same tips, smooth valleys.
fn soft_spikes(n: u32, depth: f32) -> Unit {
    let steps = (n as usize * 24).max(72);
    let n = n.max(1) as f32;
    (0..steps)
        .map(|index| {
            let angle = -FRAC_PI_2 + index as f32 / steps as f32 * TAU;
            let radius = 1.0 - depth / 2.0 + depth / 2.0 * (n * angle).cos();
            Point::new(radius * angle.cos(), radius * angle.sin())
        })
        .collect()
}

fn ellipse(rx: f32, ry: f32) -> Unit {
    (0..64)
        .map(|index| {
            let angle = index as f32 / 64.0 * TAU;
            Point::new(rx * angle.cos(), ry * angle.sin())
        })
        .collect()
}

fn polygon(count: usize, rotation: f32) -> Unit {
    (0..count)
        .map(|index| {
            let angle = rotation + index as f32 / count as f32 * TAU;
            Point::new(angle.cos(), angle.sin())
        })
        .collect()
}

fn arc(center: Point, radius: f32, start: f32, end: f32, steps: usize) -> Unit {
    (0..=steps)
        .map(|index| {
            let angle = start + (end - start) * index as f32 / steps as f32;
            Point::new(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        })
        .collect()
}

fn arch() -> Unit {
    let mut points = arc(Point::new(0.0, 0.0), 1.0, PI, TAU, 32);
    points.push(Point::new(1.0, 1.0));
    points.push(Point::new(-1.0, 1.0));
    points
}

fn fan() -> Unit {
    let mut points = vec![Point::new(0.0, 1.0)];
    points.extend(arc(
        Point::new(0.0, 1.0),
        2.0_f32.sqrt(),
        -3.0 * PI / 4.0,
        -PI / 4.0,
        32,
    ));
    points
}

fn semicircle() -> Unit {
    arc(Point::new(0.0, 0.5), 1.0, PI, TAU, 48)
}

fn pill() -> Unit {
    let mut points = arc(Point::new(0.45, 0.0), 0.55, -FRAC_PI_2, FRAC_PI_2, 24);
    points.extend(arc(
        Point::new(-0.45, 0.0),
        0.55,
        FRAC_PI_2,
        3.0 * FRAC_PI_2,
        24,
    ));
    points
}

fn clamshell() -> Unit {
    (0..=60)
        .map(|index| {
            let angle = PI + index as f32 / 60.0 * PI;
            let radius = 0.94 + 0.06 * (3.0 * angle).cos();
            Point::new(radius * angle.cos(), 0.5 + radius * angle.sin())
        })
        .collect()
}

fn ghostish() -> Unit {
    let mut points = arc(Point::new(0.0, 0.2), 1.0, PI, TAU, 32);
    points.push(Point::new(0.9, 0.85));
    for index in 1..=24 {
        let t = index as f32 / 24.0;
        points.push(Point::new(
            0.9 - 1.8 * t,
            0.85 + 0.1 * (3.0 * PI * t).sin().abs(),
        ));
    }
    points
}

fn bun() -> Unit {
    let mut points = arc(Point::new(0.0, 0.25), 1.0, PI, TAU, 40);
    points.push(Point::new(0.9, 0.9));
    points.push(Point::new(0.0, 0.98));
    points.push(Point::new(-0.9, 0.9));
    points
}

fn heart() -> Unit {
    let mut points = bezier(
        Point::new(0.0, 0.95),
        Point::new(-1.3, 0.2),
        Point::new(-1.3, -0.8),
        Point::new(0.0, 0.15),
        32,
    );
    points.extend(bezier(
        Point::new(0.0, 0.15),
        Point::new(1.3, -0.8),
        Point::new(1.3, 0.2),
        Point::new(0.0, 0.95),
        32,
    ));
    points
}

fn bezier(start: Point, first: Point, second: Point, end: Point, steps: usize) -> Unit {
    (0..=steps)
        .map(|index| {
            let t = index as f32 / steps as f32;
            let u = 1.0 - t;
            let weight = |a: f32, b: f32| u * u * u * a + 3.0 * u * u * t * b;
            Point::new(
                weight(start.x, first.x) + 3.0 * u * t * t * second.x + t * t * t * end.x,
                weight(start.y, first.y) + 3.0 * u * t * t * second.y + t * t * t * end.y,
            )
        })
        .collect()
}

/// Trace the outer edge of a row-convex 6×6 bitmap clockwise.
fn staircase(left: &[f32], right: &[f32]) -> Unit {
    let rows = left.len().min(right.len());
    if rows == 0 {
        return Unit::new();
    }
    let cell = 2.0 / rows as f32;
    let x = |column: f32| -1.0 + column * cell;
    let y = |row: f32| -1.0 + row * cell;
    let mut points = vec![Point::new(x(left[0]), y(0.0))];
    points.push(Point::new(x(right[0]), y(0.0)));
    for row in 0..rows {
        let bottom = y(row as f32 + 1.0);
        points.push(Point::new(x(right[row]), bottom));
        if row + 1 < rows && right[row + 1] != right[row] {
            points.push(Point::new(x(right[row + 1]), bottom));
        }
    }
    points.push(Point::new(x(left[rows - 1]), y(rows as f32)));
    for row in (0..rows).rev() {
        let top = y(row as f32);
        points.push(Point::new(x(left[row]), top));
        if row > 0 && left[row - 1] != left[row] {
            points.push(Point::new(x(left[row - 1]), top));
        }
    }
    if points.last() == points.first() {
        points.pop();
    }
    points
}

fn pixel_circle() -> Unit {
    staircase(
        &[2.0, 1.0, 0.0, 0.0, 1.0, 2.0],
        &[4.0, 5.0, 6.0, 6.0, 5.0, 4.0],
    )
}

fn pixel_triangle() -> Unit {
    staircase(
        &[2.0, 1.0, 1.0, 0.0, 0.0, 0.0],
        &[4.0, 5.0, 5.0, 6.0, 6.0, 6.0],
    )
}

fn scale(unit: Unit, size: f32) -> Vec<Point> {
    let center = size / 2.0;
    let inner = (size / 2.0 - 2.0).max(0.0);
    unit.into_iter()
        .map(|point| Point::new(center + point.x * inner, center + point.y * inner))
        .collect()
}

impl Shape {
    /// Outline points inside a `size`×`size` canvas, 2 px from the edge.
    pub fn points(self, size: f32) -> Vec<Point> {
        let unit: Unit = match self {
            Self::Circle => ellipse(1.0, 1.0),
            Self::Square => vec![
                Point::new(-1.0, -1.0),
                Point::new(1.0, -1.0),
                Point::new(1.0, 1.0),
                Point::new(-1.0, 1.0),
            ],
            Self::Slanted => vec![
                Point::new(-0.8, -1.0),
                Point::new(1.0, -1.0),
                Point::new(0.8, 1.0),
                Point::new(-1.0, 1.0),
            ],
            Self::Arch => arch(),
            Self::Fan => fan(),
            Self::Arrow => vec![
                Point::new(-1.0, -0.32),
                Point::new(-0.1, -0.32),
                Point::new(-0.1, -0.85),
                Point::new(1.0, 0.0),
                Point::new(-0.1, 0.85),
                Point::new(-0.1, 0.32),
                Point::new(-1.0, 0.32),
            ],
            Self::Semicircle => semicircle(),
            Self::Oval => ellipse(1.0, 0.62),
            Self::Pill => pill(),
            Self::Triangle => vec![
                Point::new(0.0, -1.0),
                Point::new(0.92, 0.78),
                Point::new(-0.92, 0.78),
            ],
            Self::Diamond => vec![
                Point::new(0.0, -1.0),
                Point::new(0.8, 0.0),
                Point::new(0.0, 1.0),
                Point::new(-0.8, 0.0),
            ],
            Self::Clamshell => clamshell(),
            Self::Pentagon => polygon(5, -FRAC_PI_2),
            Self::Hexagon => polygon(6, 0.0),
            Self::Gem => vec![
                Point::new(0.0, -1.0),
                Point::new(0.75, -0.55),
                Point::new(0.95, 0.25),
                Point::new(0.0, 1.0),
                Point::new(-0.95, 0.25),
                Point::new(-0.75, -0.55),
            ],
            Self::Sun => soft_spikes(12, 0.16),
            Self::VerySunny => soft_spikes(16, 0.26),
            Self::Cookie4 => lobes(4, 0.06),
            Self::Cookie6 => lobes(6, 0.06),
            Self::Cookie7 => lobes(7, 0.06),
            Self::Cookie9 => lobes(9, 0.06),
            Self::Cookie12 => lobes(12, 0.06),
            Self::Ghostish => ghostish(),
            Self::Clover => lobes(4, 0.18),
            Self::Clover8 => lobes(8, 0.18),
            Self::Burst => spikes(16, 0.28),
            Self::SoftBurst => soft_spikes(16, 0.18),
            Self::Boom => spikes(10, 0.34),
            Self::SoftBoom => soft_spikes(10, 0.22),
            Self::Flower => lobes(8, 0.10),
            Self::Puffy => lobes(10, 0.04),
            Self::PuffyDiamond => lobes(4, 0.10),
            Self::PixelCircle => pixel_circle(),
            Self::PixelTriangle => pixel_triangle(),
            Self::Bun => bun(),
            Self::Heart => heart(),
        };
        scale(unit, size)
    }
}
