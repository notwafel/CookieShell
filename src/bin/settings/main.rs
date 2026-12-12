#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

//! CookieShell settings: a normal xdg window that edits the same config the
//! shell reads.

mod app;
mod design;
mod home;
mod message;
mod pages;
mod profile;
mod rail;
mod save;

use std::process::ExitCode;

fn main() -> ExitCode {
    cookieshell::util::logging::init();
    let (config, warnings) = cookieshell::config::load_or_default(&cookieshell::config::path());
    for warning in warnings {
        eprintln!("{warning}");
    }
    match app::run(config) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
