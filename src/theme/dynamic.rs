//! The `dynamic` palette: sampled from the wallpaper, no I/O in the pure part.

use std::path::Path;

use iced::Color;

use crate::theme::{DANGER, DEFAULT_ACCENT, Palette, parse_color};

/// Pixels below this alpha do not contribute to the sample.
const ALPHA_MIN: u8 = 16;
/// Hue buckets across the color wheel.
const BUCKETS: usize = 12;
/// Highest lightness the background may keep, so text stays readable.
const BG_LIGHTNESS: f32 = 0.16;
/// Saturation under which an image counts as grayscale.
const GRAY_SATURATION: f32 = 0.08;

/// Sample a palette from RGBA pixels; `None` when every pixel is transparent.
///
/// Pixels are grouped into twelve hue buckets. The darkest bucket supplies the
/// background (same hue, darkened), the most saturated readable bucket the
/// accent; a grayscale image keeps [`DEFAULT_ACCENT`].
pub fn palette_from_rgba(pixels: &[u8], width: u32, height: u32) -> Option<Palette> {
    let expected = width as usize * height as usize * 4;
    let pixels = pixels.get(..expected)?;
    let mut buckets = [Bucket::default(); BUCKETS];
    for pixel in pixels.chunks_exact(4) {
        if pixel[3] < ALPHA_MIN {
            continue;
        }
        let (hue, saturation, lightness) = rgb_to_hsl(rgba_color(pixel));
        let index = ((hue / (360.0 / BUCKETS as f32)) as usize).min(BUCKETS - 1);
        buckets[index].add(pixel, saturation, lightness);
    }
    let filled: Vec<&Bucket> = buckets.iter().filter(|bucket| bucket.count > 0).collect();
    if filled.is_empty() {
        return None;
    }

    let darkest = filled
        .iter()
        .min_by(|a, b| a.mean_lightness().total_cmp(&b.mean_lightness()))?;
    let (hue, saturation, lightness) = rgb_to_hsl(darkest.mean_color());
    let bg = hsl_to_color(hue, saturation, lightness.min(BG_LIGHTNESS), 0.87);

    let accent_bucket = filled
        .iter()
        .filter(|bucket| (0.35..=0.80).contains(&bucket.mean_lightness()))
        .max_by(|a, b| a.mean_saturation().total_cmp(&b.mean_saturation()))
        .or_else(|| {
            filled
                .iter()
                .max_by(|a, b| a.mean_saturation().total_cmp(&b.mean_saturation()))
        });
    let accent = match accent_bucket {
        Some(bucket) if bucket.mean_saturation() >= GRAY_SATURATION => {
            let color = bucket.mean_color();
            Color { a: 1.0, ..color }
        }
        _ => parse_color(DEFAULT_ACCENT).unwrap_or(Color::WHITE),
    };

    let fg = mix(Color::WHITE, accent, 0.08);
    Some(Palette {
        bg,
        fg,
        muted: mix(fg, bg, 0.45),
        accent,
        border: Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 0.10,
        },
        danger: parse_color(DANGER).unwrap_or(Color::WHITE),
    })
}

/// Decode a PNG or JPEG wallpaper, shrink it to at most 64×64 and sample it.
pub fn from_path(path: &Path) -> Option<Palette> {
    let image = ::image::open(path).ok()?;
    let thumbnail = image.thumbnail(64, 64);
    let rgba = thumbnail.to_rgba8();
    palette_from_rgba(rgba.as_raw(), rgba.width(), rgba.height())
}

/// Sums for one hue bucket; the mean is the bucket color.
#[derive(Clone, Copy, Default)]
struct Bucket {
    count: u64,
    red: u64,
    green: u64,
    blue: u64,
    saturation: f32,
    lightness: f32,
}

impl Bucket {
    fn add(&mut self, pixel: &[u8], saturation: f32, lightness: f32) {
        let channel = |index: usize| u64::from(pixel.get(index).copied().unwrap_or(0));
        self.count += 1;
        self.red += channel(0);
        self.green += channel(1);
        self.blue += channel(2);
        self.saturation += saturation;
        self.lightness += lightness;
    }

    fn mean_color(&self) -> Color {
        let count = self.count.max(1) as f32 * 255.0;
        Color {
            r: self.red as f32 / count,
            g: self.green as f32 / count,
            b: self.blue as f32 / count,
            a: 1.0,
        }
    }

    fn mean_saturation(&self) -> f32 {
        self.saturation / self.count.max(1) as f32
    }

    fn mean_lightness(&self) -> f32 {
        self.lightness / self.count.max(1) as f32
    }
}

fn rgba_color(pixel: &[u8]) -> Color {
    Color {
        r: f32::from(pixel[0]) / 255.0,
        g: f32::from(pixel[1]) / 255.0,
        b: f32::from(pixel[2]) / 255.0,
        a: 1.0,
    }
}

/// Hue in degrees, saturation and lightness in `0..=1`.
fn rgb_to_hsl(color: Color) -> (f32, f32, f32) {
    let (r, g, b) = (color.r, color.g, color.b);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let lightness = (max + min) / 2.0;
    let delta = max - min;
    if delta <= f32::EPSILON {
        return (0.0, 0.0, lightness);
    }
    let saturation = if lightness > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };
    let hue = if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    } * 60.0;
    (hue, saturation, lightness)
}

/// Inverse of [`rgb_to_hsl`]; `alpha` is kept as given.
fn hsl_to_color(hue: f32, saturation: f32, lightness: f32, alpha: f32) -> Color {
    let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * saturation;
    let sector = (hue / 60.0).rem_euclid(6.0);
    let second = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };
    let base = lightness - chroma / 2.0;
    Color {
        r: r + base,
        g: g + base,
        b: b + base,
        a: alpha,
    }
}

/// `a` moved `t` of the way towards `b`, fully opaque.
fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
        rgba.iter()
            .copied()
            .cycle()
            .take((width * height * 4) as usize)
            .collect()
    }

    #[test]
    fn solid_blue_gets_a_blue_accent_and_a_dark_background() {
        let pixels = solid(8, 8, [51, 102, 255, 255]);
        let palette = palette_from_rgba(&pixels, 8, 8).expect("opaque pixels");
        let (hue, _, _) = rgb_to_hsl(palette.accent);
        assert!((200.0..=260.0).contains(&hue), "accent hue {hue}");
        let (_, _, lightness) = rgb_to_hsl(palette.bg);
        assert!(lightness <= 0.17, "bg lightness {lightness}");
    }

    #[test]
    fn grayscale_gets_the_default_accent() {
        let pixels = solid(4, 4, [128, 128, 128, 255]);
        let palette = palette_from_rgba(&pixels, 4, 4).expect("opaque pixels");
        assert_eq!(
            palette.accent,
            parse_color(DEFAULT_ACCENT).expect("default accent")
        );
    }

    #[test]
    fn fully_transparent_pixels_are_none() {
        let pixels = solid(4, 4, [0, 0, 0, 0]);
        assert!(palette_from_rgba(&pixels, 4, 4).is_none());
    }

    #[test]
    fn the_alpha_cutoff_is_sixteen() {
        assert!(
            palette_from_rgba(&[51, 102, 255, 15], 1, 1).is_none(),
            "alpha 15 is skipped"
        );
        assert!(
            palette_from_rgba(&[51, 102, 255, 16], 1, 1).is_some(),
            "alpha 16 is sampled"
        );
    }

    #[test]
    fn a_single_pixel_is_some() {
        assert!(palette_from_rgba(&[255, 0, 0, 255], 1, 1).is_some());
    }

    #[test]
    fn a_missing_wallpaper_is_none() {
        assert!(from_path(Path::new("/nonexistent/wallpaper.png")).is_none());
    }
}
