//! Messages and the normal-window settings for the settings app.

use iced::Task;
use iced::window::Id;
use iced_exwlshell::actions::IcedXdgWindowSettings;
use iced_exwlshell::reexport::{BlurOption, PixelSize};
use iced_exwlshell::to_exwlshell_message;

use cookieshell::theme::FontKind;

use crate::desktops::Field;
use crate::pages::Page;
use crate::pages::appearance::AppearanceTab;
use crate::pages::desktop::DesktopTab;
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
    /// Live text scale; every change is saved and the debounce coalesces.
    FontsSizeChanged(f32),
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
    /// Corner multiplier; saved as it changes.
    CornersChanged(f32),
    ResetShapes,
    /// Flip the Icons-in-switches switch.
    ComponentsToggle(bool),
    /// Slider thickness; saved as it changes.
    SliderThickness(f32),
    /// Toggle the wavy progress preview.
    WavyProgress(bool),
    /// Progress thickness; saved as it changes.
    ProgressThickness(f32),
    ResetComponents,
    /// Cursor size; saved and written to the env as it changes.
    CursorSize(f32),
    /// Choose a cursor theme by directory name; empty keeps the system default.
    CursorThemeSelected(String),
    ResetCursors,
    /// Jump to the Shapes tab from the Components page.
    OpenShapes,
    /// Window border thickness in px; saved as it changes.
    WindowBorder(f32),
    /// Window corner radius in px; saved as it changes.
    WindowCornerRadius(f32),
    /// Flip the window shadow switch.
    WindowShadows(bool),
    /// Window shadow thickness in px; saved as it changes.
    WindowShadowThickness(f32),
    /// Window shadow opacity in percent; saved as it changes.
    WindowShadowIntensity(f32),
    /// Flip the shell shadow master switch.
    ShellShadows(bool),
    /// Flip the shadow under the bar.
    ShellBar(bool),
    /// Flip the shadow under panels and pop-ups.
    ShellPanels(bool),
    /// Flip the shadow under desktop widgets.
    ShellWidgets(bool),
    /// Flip the shadow under notifications.
    ShellNotifications(bool),
    /// Shell shadow thickness in px; saved as it changes.
    ShellThickness(f32),
    /// Shell shadow opacity in percent; saved as it changes.
    ShellIntensity(f32),
    ResetWindows,
    /// Switch the Desktop tab.
    DesktopTab(DesktopTab),
    /// Show Fastfetch when a terminal opens; writes or removes the shell init.
    TerminalToggle(bool),
    /// Choose the Fastfetch logo: `distro`, `cookie` or `none`.
    FastfetchLogo(String),
    /// Choose the Fastfetch preset: `everything`, `main` or `little`.
    FastfetchInfo(String),
    /// Choose word or icon labels.
    FastfetchLabels(String),
    /// Color logo and labels with the theme accent.
    FastfetchColors(bool),
    /// Choose the shell: `fish`, `zsh` or `bash`.
    ShellSelected(String),
    ResetTerminal,
    /// Choose the canvas mode: `canvas` or `fixed`.
    InfinityMode(String),
    /// Flip the snap-back switch.
    InfinitySnap(bool),
    /// Idle threshold in ms; saved as it changes.
    InfinityIdle(f32),
    /// Active radius in canvas units; saved as it changes.
    InfinityRadius(f32),
    /// Append a desktop; refused at the maximum.
    DesktopAdd,
    /// Remove one desktop; the last one is kept.
    DesktopRemove(usize),
    /// Edit a desktop name as it is typed.
    DesktopRename(usize, String),
    /// Edit one desktop field as it is typed.
    DesktopField(usize, Field, String),
    /// Restore one `main` desktop at 0,0 zoom 1.
    ResetDesktops,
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
