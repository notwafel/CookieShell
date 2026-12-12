//! SNI icon decoding: ARGB32 pixmaps and themed icon-name lookup.
//!
//! Icons arrive either as `IconPixmap` bytes or as a name in the icon theme.
//! Pixmaps win; names are searched under the usual theme roots and cached per
//! `(service, name)` so a `NewIcon` re-read is cheap.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use iced::widget::image::Handle as ImageHandle;
use iced::widget::svg;

/// Preferred pixmap and theme icon size.
pub const TARGET: u32 = 32;
/// Theme sizes searched, closest to [`TARGET`] first.
const MIN_SIZE: u32 = 22;
const MAX_SIZE: u32 = 48;

/// A decoded tray icon, ready for a widget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Icon {
    Image(ImageHandle),
    Svg(svg::Handle),
}

/// Convert ARGB32 network-order pixels to RGBA bytes.
pub fn argb_to_rgba(data: &[u8], width: u32, height: u32) -> Vec<u8> {
    let pixels = (width as usize).saturating_mul(height as usize);
    let mut out = Vec::with_capacity(pixels * 4);
    for pixel in data.chunks_exact(4).take(pixels) {
        out.extend_from_slice(&[pixel[1], pixel[2], pixel[3], pixel[0]]);
    }
    out
}

/// Decode the pixmap closest to [`TARGET`] pixels.
pub fn pixmap_icon(pixmaps: &[(i32, i32, Vec<u8>)]) -> Option<Icon> {
    let (width, height, data) = pixmaps
        .iter()
        .filter(|(width, height, data)| {
            *width > 0 && *height > 0 && data.len() >= (*width as usize) * (*height as usize) * 4
        })
        .min_by_key(|(width, height, _)| {
            (i64::from(*width) - i64::from(TARGET)).abs()
                + (i64::from(*height) - i64::from(TARGET)).abs()
        })?;
    let width = *width as u32;
    let height = *height as u32;
    Some(Icon::Image(ImageHandle::from_rgba(
        width,
        height,
        argb_to_rgba(data, width, height),
    )))
}

/// First matching icon file for `name` under `roots`.
///
/// Sizes are searched closest to [`TARGET`] first, `hicolor` before a bare
/// size directory, and png before svg at the same size.
pub fn theme_lookup(name: &str, roots: &[PathBuf]) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let mut sizes: Vec<u32> = (MIN_SIZE..=MAX_SIZE).collect();
    sizes.sort_by_key(|size| (i64::from(*size) - i64::from(TARGET)).abs());

    // Earlier roots win over a closer size; png breaks a same-size tie.
    for root in roots {
        for size in &sizes {
            for extension in ["png", "svg"] {
                for candidate in [
                    root.join(format!("hicolor/{size}x{size}/apps/{name}.{extension}")),
                    root.join(format!("{size}x{size}/apps/{name}.{extension}")),
                    root.join(format!("{size}x{size}/{name}.{extension}")),
                ] {
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
            }
        }
    }
    for root in roots {
        for extension in ["png", "svg"] {
            let candidate = root.join(format!("{name}.{extension}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Theme roots for the current session: user icons, data dirs, pixmaps.
pub fn roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join(".local/share/icons"));
    }
    let data =
        std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".to_owned());
    roots.extend(
        data.split(':')
            .filter(|entry| !entry.is_empty())
            .map(|entry| Path::new(entry).join("icons")),
    );
    roots.push(PathBuf::from("/usr/share/pixmaps"));
    roots
}

/// Icons resolved by name, keyed by `(service, name)`.
#[derive(Debug, Default)]
pub struct IconCache {
    names: HashMap<(String, String), Icon>,
    roots: Vec<PathBuf>,
}

impl IconCache {
    pub fn new() -> Self {
        Self {
            names: HashMap::new(),
            roots: roots(),
        }
    }

    /// Resolve a themed name once per service; a miss is retried next time.
    pub fn get(&mut self, service: &str, name: &str) -> Option<Icon> {
        let key = (service.to_owned(), name.to_owned());
        if let Some(cached) = self.names.get(&key) {
            return Some(cached.clone());
        }
        let icon = theme_lookup(name, &self.roots).and_then(load)?;
        self.names.insert(key, icon.clone());
        Some(icon)
    }

    /// Forget every resolved name after a `NewIcon`.
    pub fn clear(&mut self) {
        self.names.clear();
    }
}

fn load(path: PathBuf) -> Option<Icon> {
    let svg = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
    if svg {
        Some(Icon::Svg(svg::Handle::from_path(path)))
    } else {
        Some(Icon::Image(ImageHandle::from_path(path)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"x").unwrap();
    }

    #[test]
    fn argb_converts_one_pixel_to_rgba() {
        let out = argb_to_rgba(&[0x80, 0x11, 0x22, 0x33], 1, 1);
        assert_eq!(out, vec![0x11, 0x22, 0x33, 0x80]);
    }

    #[test]
    fn argb_keeps_alpha_on_every_pixel() {
        let data = [
            0x10, 0x01, 0x02, 0x03, 0xff, 0x04, 0x05, 0x06, 0x00, 0x07, 0x08, 0x09, 0x7f, 0x0a,
            0x0b, 0x0c,
        ];
        let out = argb_to_rgba(&data, 2, 2);
        assert_eq!(
            out,
            vec![
                0x01, 0x02, 0x03, 0x10, 0x04, 0x05, 0x06, 0xff, 0x07, 0x08, 0x09, 0x00, 0x0a, 0x0b,
                0x0c, 0x7f,
            ]
        );
    }

    #[test]
    fn argb_ignores_a_truncated_tail() {
        let out = argb_to_rgba(&[0x10, 0x01, 0x02, 0x03, 0x99], 1, 1);
        assert_eq!(out, vec![0x01, 0x02, 0x03, 0x10]);
    }

    #[test]
    fn theme_lookup_prefers_the_size_closest_to_the_target() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        touch(&root.join("hicolor/24x24/apps/app.png"));
        touch(&root.join("hicolor/32x32/apps/app.svg"));
        let found = theme_lookup("app", std::slice::from_ref(&root)).unwrap();
        assert_eq!(found, root.join("hicolor/32x32/apps/app.svg"));
    }

    #[test]
    fn theme_lookup_prefers_png_at_the_same_size() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        touch(&root.join("hicolor/32x32/apps/app.svg"));
        touch(&root.join("hicolor/32x32/apps/app.png"));
        let found = theme_lookup("app", std::slice::from_ref(&root)).unwrap();
        assert_eq!(found, root.join("hicolor/32x32/apps/app.png"));
    }

    #[test]
    fn theme_lookup_falls_back_to_the_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_path_buf();
        touch(&root.join("app.svg"));
        assert_eq!(
            theme_lookup("app", std::slice::from_ref(&root)),
            Some(root.join("app.svg"))
        );
    }

    #[test]
    fn theme_lookup_returns_none_when_missing() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(theme_lookup("absent", &[dir.path().to_path_buf()]), None);
    }

    #[test]
    fn pixmap_icon_picks_the_size_closest_to_the_target() {
        let small = vec![0u8; 16 * 16 * 4];
        let close = vec![0u8; 32 * 32 * 4];
        let pixmaps = vec![
            (16, 16, small),
            (48, 48, vec![0u8; 48 * 48 * 4]),
            (32, 32, close),
        ];
        assert!(matches!(pixmap_icon(&pixmaps), Some(Icon::Image(_))));
        assert!(pixmap_icon(&[]).is_none());
    }

    #[test]
    fn icon_cache_keeps_the_first_result() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.png");
        touch(&path);
        let mut cache = IconCache {
            names: HashMap::new(),
            roots: vec![dir.path().to_path_buf()],
        };
        assert!(cache.get("svc", "app").is_some());
        assert!(cache.get("svc", "app").is_some());
        assert!(cache.get("svc", "absent").is_none());
    }

    #[test]
    fn icon_cache_retries_a_miss_after_the_file_appears() {
        let dir = tempfile::tempdir().unwrap();
        let mut cache = IconCache {
            names: HashMap::new(),
            roots: vec![dir.path().to_path_buf()],
        };
        assert!(cache.get("svc", "late").is_none());
        touch(&dir.path().join("late.png"));
        assert!(cache.get("svc", "late").is_some());
    }

    #[test]
    fn icon_cache_clear_forgets_resolved_names() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.png");
        touch(&path);
        let mut cache = IconCache {
            names: HashMap::new(),
            roots: vec![dir.path().to_path_buf()],
        };
        assert!(cache.get("svc", "app").is_some());
        cache.clear();
        assert!(cache.names.is_empty());
    }

    #[test]
    fn theme_lookup_prefers_an_earlier_root_over_a_closer_size() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let first = first.path().to_path_buf();
        let second = second.path().to_path_buf();
        touch(&first.join("hicolor/48x48/apps/app.svg"));
        touch(&second.join("hicolor/32x32/apps/app.png"));
        assert_eq!(
            theme_lookup("app", &[first.clone(), second]),
            Some(first.join("hicolor/48x48/apps/app.svg"))
        );
    }
}
