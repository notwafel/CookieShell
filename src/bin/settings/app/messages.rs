//! Message routing.

use iced::Task;

use super::Settings;
use crate::message::Message;
use crate::pages;

impl Settings {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowClosed(id) => self.window_closed(id),
            Message::Escape => self.escape(),
            Message::SaveTick => self.save_tick(),
            Message::Navigate(page) => {
                self.page = pages::navigate(self.page, page);
                Task::none()
            }
            Message::OpenProfile => self.open_profile(),
            Message::CloseProfile => self.close_profile(),
            Message::ChangePicture => self.change_picture(),
            Message::PicturePicked(result) => self.picture_picked(result),
            Message::PictureInputChanged(value) => self.picture_input_changed(value),
            Message::ApplyPictureInput => self.apply_picture_input(),
            Message::AppearanceTab(tab) => self.select_tab(tab),
            Message::PaletteSelected(name) => self.select_palette(name),
            Message::WallpaperChanged(path) => self.wallpaper_changed(path),
            Message::CommitWallpaper => self.commit_wallpaper(),
            Message::ShapeSelected(name) => self.select_shape(name),
            Message::CornersChanged(value) => {
                self.preview_corners(value);
                Task::none()
            }
            Message::ResetShapes => {
                self.reset_shapes();
                Task::none()
            }
            Message::ComponentsToggle(value) => {
                self.toggle_component(value);
                Task::none()
            }
            Message::SliderThickness(value) => {
                self.preview_slider_thickness(value);
                Task::none()
            }
            Message::WavyProgress(value) => {
                self.set_wavy_progress(value);
                Task::none()
            }
            Message::ProgressThickness(value) => {
                self.preview_progress_thickness(value);
                Task::none()
            }
            Message::ResetComponents => {
                self.reset_components();
                Task::none()
            }
            Message::OpenShapes => self.open_shapes(),
            Message::CursorSize(value) => {
                self.preview_cursor_size(value);
                Task::none()
            }
            Message::CursorThemeSelected(theme) => {
                self.select_cursor_theme(theme);
                Task::none()
            }
            Message::ResetCursors => {
                self.reset_cursors();
                Task::none()
            }
            Message::WindowBorder(value) => {
                self.preview_window_border(value);
                Task::none()
            }
            Message::WindowCornerRadius(value) => {
                self.preview_window_corner_radius(value);
                Task::none()
            }
            Message::WindowShadows(value) => {
                self.set_window_shadows(value);
                Task::none()
            }
            Message::WindowShadowThickness(value) => {
                self.preview_window_shadow_thickness(value);
                Task::none()
            }
            Message::WindowShadowIntensity(value) => {
                self.preview_window_shadow_intensity(value);
                Task::none()
            }
            Message::ShellShadows(value) => {
                self.set_shell_shadows(value);
                Task::none()
            }
            Message::ShellBar(value) => {
                self.set_shell_bar(value);
                Task::none()
            }
            Message::ShellPanels(value) => {
                self.set_shell_panels(value);
                Task::none()
            }
            Message::ShellWidgets(value) => {
                self.set_shell_widgets(value);
                Task::none()
            }
            Message::ShellNotifications(value) => {
                self.set_shell_notifications(value);
                Task::none()
            }
            Message::ShellThickness(value) => {
                self.preview_shell_thickness(value);
                Task::none()
            }
            Message::ShellIntensity(value) => {
                self.preview_shell_intensity(value);
                Task::none()
            }
            Message::ResetWindows => {
                self.reset_windows();
                Task::none()
            }
            Message::DesktopTab(tab) => {
                self.select_desktop_tab(tab);
                Task::none()
            }
            Message::TerminalToggle(value) => {
                self.set_terminal_fastfetch(value);
                Task::none()
            }
            Message::FastfetchLogo(name) => {
                self.select_fastfetch_logo(name);
                Task::none()
            }
            Message::FastfetchInfo(name) => {
                self.select_fastfetch_info(name);
                Task::none()
            }
            Message::FastfetchLabels(name) => {
                self.select_fastfetch_labels(name);
                Task::none()
            }
            Message::FastfetchColors(value) => {
                self.set_fastfetch_colors(value);
                Task::none()
            }
            Message::ShellSelected(name) => {
                self.select_shell(name);
                Task::none()
            }
            Message::ResetTerminal => {
                self.reset_terminal();
                Task::none()
            }
            Message::InfinityMode(mode) => {
                self.select_infinity_mode(mode);
                Task::none()
            }
            Message::InfinitySnap(value) => {
                self.set_snap_back(value);
                Task::none()
            }
            Message::InfinityIdle(value) => {
                self.set_idle_ms(value);
                Task::none()
            }
            Message::InfinityRadius(value) => {
                self.set_active_radius(value);
                Task::none()
            }
            Message::DesktopAdd => {
                self.add_desktop();
                Task::none()
            }
            Message::DesktopRemove(index) => {
                self.remove_desktop(index);
                Task::none()
            }
            Message::DesktopRename(index, name) => {
                self.rename_desktop(index, name);
                Task::none()
            }
            Message::DesktopField(index, field, value) => {
                self.set_desktop_field(index, field, value);
                Task::none()
            }
            Message::ResetDesktops => {
                self.reset_desktops();
                Task::none()
            }
            other => self.update_fonts(other),
        }
    }
}
