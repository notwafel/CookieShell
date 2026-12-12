//! Hex color parsing shared by palettes, config and the dynamic sampler.

use iced::Color;

/// Parse `#rgb`, `#rrggbb` or `#rrggbbaa`; anything else is `None`.
pub fn parse_color(value: &str) -> Option<Color> {
    let bytes = value.strip_prefix('#')?.as_bytes();
    let (r, g, b, a) = match bytes.len() {
        3 => (
            nibble(*bytes.first()?)? * 17,
            nibble(*bytes.get(1)?)? * 17,
            nibble(*bytes.get(2)?)? * 17,
            255,
        ),
        6 => (
            byte_at(bytes, 0)?,
            byte_at(bytes, 2)?,
            byte_at(bytes, 4)?,
            255,
        ),
        8 => (
            byte_at(bytes, 0)?,
            byte_at(bytes, 2)?,
            byte_at(bytes, 4)?,
            byte_at(bytes, 6)?,
        ),
        _ => return None,
    };
    Some(Color {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: f32::from(a) / 255.0,
    })
}

fn nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn byte_at(bytes: &[u8], index: usize) -> Option<u8> {
    Some(nibble(*bytes.get(index)?)? * 16 + nibble(*bytes.get(index + 1)?)?)
}
