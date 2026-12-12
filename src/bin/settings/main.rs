#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

//! CookieShell settings: a normal xdg window that edits the same config the
//! shell reads.

mod app;
mod cursors;
mod design;
mod desktops;
mod fastfetch;
mod font_picker;
mod home;
mod message;
mod pages;
mod profile;
mod rail;
mod save;
mod widgets;

use std::process::ExitCode;

use iced_exwlshell::redraw::Scope;

use cookieshell::config::Config;

use crate::app::Settings;
use crate::message::Message;

fn main() -> ExitCode {
    cookieshell::util::logging::init();
    let (config, warnings) = cookieshell::config::load_or_default(&cookieshell::config::path());
    for warning in warnings {
        eprintln!("{warning}");
    }
    match run(config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(config: Config) -> iced_exwlshell::Result {
    let boot = config;
    iced_exwlshell::daemon(
        move || {
            let mut settings = Settings::new(boot.clone());
            let (id, task) = crate::message::open_window();
            settings.window = Some(id);
            (settings, task)
        },
        crate::message::APP_ID,
        Settings::update,
        Settings::view,
    )
    .style(
        |state: &Settings, _theme: &iced::Theme| iced::theme::Style {
            background_color: iced::Color::TRANSPARENT,
            text_color: state.theme.palette.fg,
        },
    )
    .subscription(Settings::subscription)
    .redraw_scope(|message| match message {
        Message::SaveTick | Message::Noop => Scope::None,
        _ => Scope::All,
    })
    .run()
}
