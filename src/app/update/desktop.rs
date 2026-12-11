//! Desktop clicks and fixed-mode snap-back.

use iced::Task;

use crate::app::desktop_actions::{DesktopMode, should_snap, switch_task};
use crate::app::{App, Message};

pub fn pressed(app: &mut App, index: usize) -> Task<Message> {
    if app.desktop_state.active == Some(index) {
        return Task::none();
    }
    switch_task(&app.desktop_set, index)
}

pub fn tick(app: &mut App) -> Task<Message> {
    app.idle_ticks = app.idle_ticks.saturating_add(1);

    let Some(active) = app.desktop_state.active else {
        return Task::none();
    };
    let Some((x, y, _zoom)) = app.desktop_set.anchor(active) else {
        return Task::none();
    };
    let Some(camera) = app
        .feed
        .snapshot()
        .and_then(|snapshot| app.desktop_set.camera(snapshot))
    else {
        return Task::none();
    };

    let dx = camera[0] - x;
    let dy = camera[1] - y;
    let distance = (dx * dx + dy * dy).sqrt();
    let mode = DesktopMode::from_config(&app.cfg.desktops);
    let idle = app.idle_ticks.saturating_mul(1000);
    if should_snap(
        mode,
        app.cfg.desktops.snap_back,
        idle,
        distance,
        app.cfg.desktops.active_radius,
    ) && !app.snap_sent
    {
        app.snap_sent = true;
        app.idle_ticks = 0;
        return switch_task(&app.desktop_set, active);
    }
    Task::none()
}
