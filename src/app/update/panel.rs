//! Panel open/close/tab handlers; surfaces land in Task 10.

use iced::Task;

use crate::app::{App, Message};
use crate::tabs::Tab;

pub fn island_toggle(app: &mut App) -> Task<Message> {
    let open = app.panel.toggle();
    set_width(app, open);
    Task::none()
}

pub fn island_tab(app: &mut App, tab: Tab) -> Task<Message> {
    app.panel.open_tab(tab);
    set_width(app, true);
    Task::none()
}

pub fn lyrics_toggle(app: &mut App) -> Task<Message> {
    app.panel.lyrics = !app.panel.lyrics;
    Task::none()
}

pub fn panel_dismiss(app: &mut App) -> Task<Message> {
    app.panel.close();
    set_width(app, false);
    Task::none()
}

pub fn menu_dismiss(_app: &mut App) -> Task<Message> {
    Task::none()
}

/// Aim the island spring at the width matching the panel state.
fn set_width(app: &mut App, expanded: bool) {
    let width = if expanded {
        app.cfg.island.width_expanded
    } else {
        app.cfg.island.width_collapsed
    };
    app.island.set_target(width as f32);
}
