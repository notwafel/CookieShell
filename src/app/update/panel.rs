//! Panel and menu open/close/tab handlers; all paths go through the surface helpers.

use iced::Task;

use crate::app::{App, Message, surfaces};
use crate::services::ServiceState;
use crate::surfaces::menu::MenuState;
use crate::tabs::Tab;
use crate::views;
use crate::views::right::{power, status};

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

/// Power button click: the menu lists every action.
pub fn open_power_menu(app: &mut App) -> Task<Message> {
    open_menu(app, power::menu(app))
}

/// Volume icon click: slider plus mute rows; nothing without audio.
pub fn open_volume_menu(app: &mut App) -> Task<Message> {
    if !matches!(app.audio, ServiceState::Ready(_)) {
        return Task::none();
    }
    open_menu(app, status::menu(app))
}

/// Island right click: the quick menu; nothing without audio or a player.
pub fn open_island_menu(app: &mut App) -> Task<Message> {
    let audio = matches!(app.audio, ServiceState::Ready(_));
    let music = matches!(app.music, ServiceState::Ready(_));
    if !audio && !music {
        return Task::none();
    }
    open_menu(app, views::island::quick_menu(app))
}

pub fn open_menu(app: &mut App, state: MenuState) -> Task<Message> {
    if app.feed.fullscreen().is_some() {
        return close(app);
    }
    app.pending_confirm = None;
    app.volume_preview = None;
    app.tray_menu = None;
    app.pending_tray_menu = None;
    app.menu = state;
    // `surfaces::open_menu` closes the panel window while `panel.open` is still
    // true; clearing the flag first would leak a mapped panel.
    let task = surfaces::open_menu(app);
    sync_width(app);
    task
}

fn open(app: &mut App) -> Task<Message> {
    if app.feed.fullscreen().is_some() {
        return close(app);
    }
    app.pending_confirm = None;
    app.volume_preview = None;
    app.tray_menu = None;
    app.pending_tray_menu = None;
    let task = surfaces::open_panel(app);
    sync_width(app);
    task
}

fn close(app: &mut App) -> Task<Message> {
    app.panel.close();
    app.menu.open = false;
    app.tray_menu = None;
    app.pending_tray_menu = None;
    app.pending_confirm = None;
    app.volume_preview = None;
    sync_width(app);
    surfaces::close_overlays(app)
}

/// Aim the island spring at the width matching the panel state.
pub(crate) fn sync_width(app: &mut App) {
    let width = if app.panel.open {
        app.cfg.island.width_expanded
    } else {
        app.cfg.island.width_collapsed
    };
    app.island.set_target(width as f32);
}
