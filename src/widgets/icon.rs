//! Embedded SVG icons, tinted through the SVG style color.

use iced::widget::svg::{self, Handle};
use iced::{Color, Element};

pub const ARCH: &[u8] = include_bytes!("../../assets/icons/arch.svg");
pub const BATTERY: &[u8] = include_bytes!("../../assets/icons/battery.svg");
pub const BLUETOOTH: &[u8] = include_bytes!("../../assets/icons/bluetooth.svg");
pub const CHEVRON_LEFT: &[u8] = include_bytes!("../../assets/icons/chevron-left.svg");
pub const CHEVRON_RIGHT: &[u8] = include_bytes!("../../assets/icons/chevron-right.svg");
pub const HEADPHONES: &[u8] = include_bytes!("../../assets/icons/headphones.svg");
pub const MICROPHONE: &[u8] = include_bytes!("../../assets/icons/microphone.svg");
pub const PAUSE: &[u8] = include_bytes!("../../assets/icons/pause.svg");
pub const PLAY: &[u8] = include_bytes!("../../assets/icons/play.svg");
pub const POWER: &[u8] = include_bytes!("../../assets/icons/power.svg");
pub const SKIP_BACK: &[u8] = include_bytes!("../../assets/icons/skip-back.svg");
pub const SKIP_FORWARD: &[u8] = include_bytes!("../../assets/icons/skip-forward.svg");
pub const TRAY_CHEVRON: &[u8] = include_bytes!("../../assets/icons/tray-chevron.svg");
pub const VOLUME: &[u8] = include_bytes!("../../assets/icons/volume.svg");
pub const VOLUME_MUTED: &[u8] = include_bytes!("../../assets/icons/volume-muted.svg");
pub const WIFI: &[u8] = include_bytes!("../../assets/icons/wifi.svg");

/// App id to embedded icon. No per-app SVGs are committed yet, so every id
/// falls back to the generic dot in the left zone.
///
/// shortcut: real app icons are polish; add a static match when assets land.
pub fn app_icon(_app_id: &str) -> Option<&'static [u8]> {
    None
}

/// A square icon of `size` logical pixels, tinted `color`.
pub fn icon<'a, M: 'a>(bytes: &'static [u8], size: f32, color: Color) -> Element<'a, M> {
    iced::widget::svg(Handle::from_memory(bytes))
        .width(size)
        .height(size)
        .style(move |_theme, _status| svg::Style { color: Some(color) })
        .into()
}
