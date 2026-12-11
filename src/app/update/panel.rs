//! Panel open/close/tab handlers; all paths go through the surface helpers.

use iced::Task;

use crate::app::{App, Message, surfaces};
use crate::tabs::Tab;

pub fn island_toggle(app: &mut App) -> Task<Message> {
    if app.panel.toggle() {
        open(app)
    } else {
        close(app)
    }
}

pub fn island_tab(app: &mut App, tab: Tab) -> Task<Message> {
    let was_open = app.panel.open;
    app.panel.open_tab(tab);
    if was_open {
        sync_width(app);
        surfaces::resize_panel(app)
    } else {
        open(app)
    }
}

pub fn lyrics_toggle(app: &mut App) -> Task<Message> {
    app.panel.lyrics = !app.panel.lyrics;
    if app.panel.open {
        surfaces::resize_panel(app)
    } else {
        Task::none()
    }
}

pub fn panel_dismiss(app: &mut App) -> Task<Message> {
    close(app)
}

pub fn menu_dismiss(_app: &mut App) -> Task<Message> {
    Task::none()
}

fn open(app: &mut App) -> Task<Message> {
    if app.feed.fullscreen().is_some() {
        return close(app);
    }
    let task = surfaces::open_panel(app);
    sync_width(app);
    task
}

fn close(app: &mut App) -> Task<Message> {
    app.panel.close();
    sync_width(app);
    surfaces::close_panel(app)
}

/// Aim the island spring at the width matching the panel state.
fn sync_width(app: &mut App) {
    let width = if app.panel.open {
        app.cfg.island.width_expanded
    } else {
        app.cfg.island.width_collapsed
    };
    app.island.set_target(width as f32);
}
