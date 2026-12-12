//! Messages and the normal-window settings for the settings app.

use iced::Task;
use iced::window::Id;
use iced_exwlshell::actions::IcedXdgWindowSettings;
use iced_exwlshell::reexport::{BlurOption, PixelSize};
use iced_exwlshell::to_exwlshell_message;

use cookieshell::theme::FontKind;

use crate::pages::Page;
use crate::pages::appearance::AppearanceTab;
use crate::pages::components::ComponentToggle;
use crate::pages::fonts::FontToggle;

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
    /// Sample the wallpaper after the field is submitted or the debounce fires.
    CommitWallpaper,
    /// Live text scale while the slider moves; saved by `CommitFontSize`.
    FontsSizeChanged(f32),
    /// Persist the text scale after the slider release.
    CommitFontSize,
    /// Flip one of the Fonts switches.
    FontsToggle(FontToggle, bool),
    /// Open the family picker for one row.
    OpenFontPicker(FontKind),
    FontPickerSearch(String),
    FontPicked(String),
    CloseFontPicker,
    ResetFonts,
    /// Font families finished loading.
    FontsLoaded,
    /// Choose a shape by library name.
    ShapeSelected(String),
    /// Live corner multiplier while the slider moves; saved by `CommitCorners`.
    CornersChanged(f32),
    /// Persist the corner multiplier after the slider release.
    CommitCorners,
    ResetShapes,
    /// Flip the Icons-in-switches switch.
    ComponentsToggle(ComponentToggle),
    /// Live slider thickness while the slider moves; saved by `CommitSliderThickness`.
    SliderThickness(f32),
    /// Persist the slider thickness after the slider release.
    CommitSliderThickness,
    /// Toggle the wavy progress preview.
    WavyProgress(bool),
    /// Live progress thickness while the slider moves; saved by `CommitProgressThickness`.
    ProgressThickness(f32),
    /// Persist the progress thickness after the slider release.
    CommitProgressThickness,
    ResetComponents,
    /// Live cursor size while the slider moves; saved by `CommitCursorSize`.
    CursorSize(f32),
    /// Persist the cursor size and rewrite the env file.
    CommitCursorSize,
    /// Choose a cursor theme by directory name; empty keeps the system default.
    CursorThemeSelected(String),
    ResetCursors,
    /// Jump to the Shapes tab from the Components page.
    OpenShapes,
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
