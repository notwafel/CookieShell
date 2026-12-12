//! Shape library: names, canvas bounds, lobe and spike counts, clamping.

use super::*;

const NAMES: [&str; 36] = [
    "circle",
    "square",
    "slanted",
    "arch",
    "fan",
    "arrow",
    "semicircle",
    "oval",
    "pill",
    "triangle",
    "diamond",
    "clamshell",
    "pentagon",
    "hexagon",
    "gem",
    "sun",
    "very sunny",
    "cookie 4",
    "cookie 6",
    "cookie 7",
    "cookie 9",
    "cookie 12",
    "ghostish",
    "clover",
    "clover 8",
    "burst",
    "soft burst",
    "boom",
    "soft boom",
    "flower",
    "puffy",
    "puffy diamond",
    "pixel circle",
    "pixel triangle",
    "bun",
    "heart",
];

fn radii(points: &[Point]) -> Vec<f32> {
    points.iter().map(|point| point.x.hypot(point.y)).collect()
}

/// Local maxima of a cyclic radius list, tolerant of equal neighbours.
fn maxima(points: &[Point]) -> usize {
    let radii = radii(points);
    let count = radii.len();
    (0..count)
        .filter(|&index| {
            let previous = radii[(index + count - 1) % count];
            let next = radii[(index + 1) % count];
            radii[index] > previous && radii[index] >= next
        })
        .count()
}

#[test]
fn all_has_the_36_names_in_order() {
    let names: Vec<&str> = Shape::ALL.iter().map(|shape| shape.name()).collect();
    assert_eq!(names, NAMES);
    assert_eq!(Shape::ALL.len(), 36);
    let mut unique = names.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), 36);
}

#[test]
fn from_name_resolves_every_shape() {
    for shape in Shape::ALL {
        assert_eq!(from_name(shape.name()), *shape, "{}", shape.name());
    }
    assert_eq!(from_name("cookie 6"), Shape::Cookie6);
    assert_eq!(from_name("Cookie6"), Shape::Cookie6);
    assert_eq!(from_name(" VERY  SUNNY "), Shape::VerySunny);
    assert_eq!(from_name("no-such-shape"), Shape::Flower);
    assert_eq!(from_name(""), Shape::Flower);
}

#[test]
fn every_outline_fits_inside_the_canvas_with_a_margin() {
    let size = 100.0;
    for shape in Shape::ALL {
        let points = shape.points(size);
        assert!(points.len() >= 3, "{} has too few points", shape.name());
        for point in points {
            assert!(
                (2.0..=98.0).contains(&point.x) && (2.0..=98.0).contains(&point.y),
                "{} leaves the canvas at {point:?}",
                shape.name()
            );
        }
    }
}

#[test]
fn pixel_shapes_sit_on_the_six_by_six_grid() {
    let size = 100.0;
    let step = (size / 2.0 - 2.0) / 3.0;
    for shape in [Shape::PixelCircle, Shape::PixelTriangle] {
        for point in shape.points(size) {
            let x = (point.x - size / 2.0) / step;
            let y = (point.y - size / 2.0) / step;
            assert!(
                (x - x.round()).abs() < 0.001 && (y - y.round()).abs() < 0.001,
                "{} leaves the grid at {point:?}",
                shape.name()
            );
        }
    }
}

#[test]
fn pixel_shapes_do_not_retrace_segments() {
    for shape in [Shape::PixelCircle, Shape::PixelTriangle] {
        let points = shape.points(100.0);
        for window in points.windows(3) {
            assert_ne!(window[0], window[1], "{} repeats a point", shape.name());
            assert_ne!(window[0], window[2], "{} retraces", shape.name());
        }
    }
}

#[test]
fn lobes_eight_has_eight_maxima() {
    assert_eq!(maxima(&lobes(8, 0.10)), 8);
}

#[test]
fn spikes_sixteen_has_sixteen_tips() {
    let points = spikes(16, 0.28);
    assert_eq!(points.len(), 32, "one tip and one valley per spike");
    assert_eq!(maxima(&points), 16);
}

#[test]
fn corner_scale_clamps_to_the_material_range() {
    assert_eq!(corner_scale(0.5), 0.5);
    assert_eq!(corner_scale(1.0), 1.0);
    assert_eq!(corner_scale(2.0), 2.0);
    assert_eq!(corner_scale(0.1), 0.5);
    assert_eq!(corner_scale(9.0), 2.0);
    assert_eq!(corner_scale(f32::NAN), 1.0);
    assert_eq!(corner_scale(f32::INFINITY), 1.0);
}
