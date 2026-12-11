//! Surface lifecycle, clock tick and keyboard events.

use iced::Task;
use iced::window::Id;
use iced_exwlshell::reexport::{NewLayerShellSettings, OutputOption};
use iced_exwlshell::shell::ShellInfo;

use crate::app::{App, Message, Role, bar_layer_settings};
use crate::util::time::bar_clock;

pub fn shell_appeared(app: &mut App, info: ShellInfo) -> Task<Message> {
    if app.registry.get(Role::Bar).is_none() {
        app.registry.set(Role::Bar, Some(info.window));
    }
    Task::none()
}

pub fn shell_closed(app: &mut App, id: Id) -> Task<Message> {
    if let Some(role) = app.registry.role(id) {
        app.registry.set(role, None);
    }
    Task::none()
}

pub fn tick(app: &mut App) -> Task<Message> {
    let (date, time) = bar_clock(&chrono::Local::now());
    if date != app.clock_date || time != app.clock_time {
        app.clock_date = date;
        app.clock_time = time;
    }
    reopen_bar(app)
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

pub fn escape(app: &mut App) -> Task<Message> {
    app.panel.close();
    Task::none()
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
            namespace: Some("cookieshell-bar".to_owned()),
            blur_option: settings.blur_option,
        },
        id,
    })
}

fn output_option(output: &str) -> OutputOption {
    match output {
        "" | "auto" => OutputOption::Active,
        name => OutputOption::OutputName(name.to_owned()),
    }
}
