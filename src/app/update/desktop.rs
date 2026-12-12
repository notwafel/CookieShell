//! Desktop clicks and fixed-mode snap-back.

use std::time::Instant;

use iced::Task;

use crate::app::desktop_actions::{DesktopMode, plan_switch, should_snap, switch_task};
use crate::app::{App, Message};

pub fn pressed(app: &mut App, index: usize) -> Task<Message> {
    if app.desktop_state.active == Some(index) {
        return Task::none();
    }
    switch_task(&app.desktop_set, index)
}

pub fn tick(app: &mut App) -> Task<Message> {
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
    let Some(last_change) = app.last_camera_change else {
        return Task::none();
    };
    if plan_switch(&app.desktop_set, active).is_empty() {
        return Task::none();
    }

    let dx = camera[0] - x;
    let dy = camera[1] - y;
    let distance = (dx * dx + dy * dy).sqrt();
    let mode = DesktopMode::from_config(&app.cfg.desktops);
    let idle = last_change.elapsed().as_millis() as u64;
    if should_snap(
        mode,
        app.cfg.desktops.snap_back,
        idle,
        distance,
        app.cfg.desktops.active_radius,
    ) && !app.snap_sent
    {
        app.snap_sent = true;
        app.last_camera_change = Some(Instant::now());
        return switch_task(&app.desktop_set, active);
    }
    Task::none()
}
