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
            Message::CommitCorners => {
                self.commit_corners();
                Task::none()
            }
            Message::ResetShapes => {
                self.reset_shapes();
                Task::none()
            }
            other => self.update_fonts(other),
        }
    }
}
