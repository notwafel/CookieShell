//! Surface lifecycle, clock tick and keyboard events.

use iced::Task;
use iced::window::Id;
use iced_exwlshell::reexport::NewLayerShellSettings;
use iced_exwlshell::shell::ShellInfo;

use crate::app::surfaces::{self, ShellAction, output_option};
use crate::app::{App, BAR_NAMESPACE, Message, Role, bar_layer_settings};
use crate::util::time::bar_clock;

pub fn shell_appeared(app: &mut App, info: ShellInfo) -> Task<Message> {
    let id = info.window;
    let action = surfaces::appeared_action(app, id);
    if action == ShellAction::Close {
        app.registry.clear_closing(id);
    }
    match action {
        ShellAction::Map(role) => {
            app.registry.set(role, Some(id));
            match role {
                Role::Panel => surfaces::resize_panel(app),
                // Entries may have changed while the menu surface was pending.
                Role::Menu => surfaces::resize_menu(app),
                Role::Bar | Role::Scrim => Task::none(),
            }
        }
        ShellAction::Close => {
            if let Some(role) = app.registry.role(id) {
                app.registry.set(role, None);
            } else {
                app.registry.cancel(id);
            }
            iced::window::close(id)
        }
        ShellAction::Ignore => Task::none(),
    }
}

pub fn shell_closed(app: &mut App, id: Id) -> Task<Message> {
    let role = app.registry.role(id);
    app.registry.cancel(id);
    app.registry.clear_closing(id);
    if let Some(role) = role {
        app.registry.set(role, None);
    }
    Task::none()
}

pub fn tick(app: &mut App) -> Task<Message> {
    let (date, time) = bar_clock(&chrono::Local::now());
    let changed = date != app.clock_date || time != app.clock_time;
    if changed {
        app.clock_date = date;
        app.clock_time = time;
    }
    let redraw = match (changed, app.registry.get(Role::Bar)) {
        (true, Some(id)) => Task::done(Message::RedrawWindow(id)),
        _ => Task::none(),
    };
    // A stale "Reboot?" label must revert even though Tick is not redrawn.
    let expired = super::power::expire_confirm(app);
    let menu_redraw = match (expired, app.registry.get(Role::Menu)) {
        (true, Some(id)) => Task::done(Message::RedrawWindow(id)),
        _ => Task::none(),
    };
    // Wheel steps coalesced inside the 40 ms window land on the next tick.
    let volume = super::audio::flush_volume_step(app);
    Task::batch([redraw, reopen_bar(app), menu_redraw, volume])
}

pub fn event(_app: &mut App, event: iced::Event) -> Task<Message> {
    use iced::keyboard::key::Named;
    match event {
        iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(Named::Escape),
            ..
        }) => Task::done(Message::Escape),
        _ => Task::none(),
    }
}

/// One 16 ms island frame; the message itself requests a redraw.
pub fn animation_tick(app: &mut App) -> Task<Message> {
    const FRAME: f32 = 1.0 / 60.0;
    app.island.update(FRAME);
    Task::none()
}

pub fn escape(app: &mut App) -> Task<Message> {
    super::panel::panel_dismiss(app)
}

fn reopen_bar(app: &mut App) -> Task<Message> {
    if app.registry.get(Role::Bar).is_some() {
        return Task::none();
    }
    if app.cfg.bar.hide_on_fullscreen && app.feed.fullscreen().is_some() {
        return Task::none();
    }
    let id = Id::unique();
    app.registry.set(Role::Bar, Some(id));
    let settings = bar_layer_settings(&app.cfg);
    Task::done(Message::NewLayerShell {
        settings: NewLayerShellSettings {
            size: settings.size,
            layer: settings.layer,
            anchor: settings.anchor,
            exclusive_zone: Some(settings.exclusive_zone),
            margin: Some(settings.margin),
            keyboard_interactivity: settings.keyboard_interactivity,
            output_option: output_option(&app.cfg.bar.output),
            events_transparent: settings.events_transparent,
            namespace: Some(BAR_NAMESPACE.to_owned()),
            blur_option: settings.blur_option,
        },
        id,
    })
}
