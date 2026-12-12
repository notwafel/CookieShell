//! Messages and the normal-window settings for the settings app.

use iced::Task;
use iced::window::Id;
use iced_exwlshell::actions::IcedXdgWindowSettings;
use iced_exwlshell::reexport::{BlurOption, PixelSize};
use iced_exwlshell::to_exwlshell_message;

use crate::pages::Page;
use crate::pages::appearance::AppearanceTab;

/// Window size in logical pixels.
pub const WINDOW_SIZE: (u32, u32) = (1180, 760);
/// xdg `app_id`, matched by desktop entries and driftwm rules.
pub const APP_ID: &str = "cookieshell-settings";

#[to_exwlshell_message]
#[derive(Debug, Clone)]
pub enum Message {
    WindowClosed(Id),
    Escape,
    Navigate(Page),
    OpenProfile,
    CloseProfile,
    /// Swallows a click on the profile card.
    Noop,
    ChangePicture,
    PicturePicked(Result<String, String>),
    PictureInputChanged(String),
    ApplyPictureInput,
    SaveTick,
    /// Switch the Appearance tab.
    AppearanceTab(AppearanceTab),
    /// Choose a palette by name; `dynamic` samples the wallpaper.
    PaletteSelected(String),
    /// Edit the wallpaper path used by the `dynamic` palette.
    WallpaperChanged(String),
}

/// Open the app window; the caller stores the id for `Escape`.
pub fn open_window() -> (Id, Task<Message>) {
    Message::base_window_open(IcedXdgWindowSettings {
        size: Some(PixelSize::px(WINDOW_SIZE.0, WINDOW_SIZE.1)),
        client_side_decorations: true,
        app_id: Some(APP_ID.to_owned()),
        blur_option: BlurOption::FullRegion,
        foreign_parent: None,
    })
}
