//! Panel open/close/tab handlers; surfaces land in Task 10.

use iced::Task;

use crate::app::{App, Message};
use crate::tabs::Tab;

pub fn island_toggle(app: &mut App) -> Task<Message> {
    app.panel.toggle();
    Task::none()
}

pub fn island_tab(app: &mut App, tab: Tab) -> Task<Message> {
    app.panel.open_tab(tab);
    Task::none()
}

pub fn lyrics_toggle(app: &mut App) -> Task<Message> {
    app.panel.lyrics = !app.panel.lyrics;
    Task::none()
}

pub fn panel_dismiss(app: &mut App) -> Task<Message> {
    app.panel.close();
    Task::none()
}

pub fn menu_dismiss(_app: &mut App) -> Task<Message> {
    Task::none()
}
