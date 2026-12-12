#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

use std::process::ExitCode;

use cookieshell::cli::{CliError, Command};
use cookieshell::ipc::server::Response;

fn main() -> ExitCode {
    match cookieshell::cli::parse(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(Command::Run) => {
            cookieshell::util::logging::init();
            let (cfg, warnings) =
                cookieshell::config::load_or_default(&cookieshell::config::path());
            for warning in warnings {
                eprintln!("{warning}");
            }
            match cookieshell::app::run(cfg) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            }
        }
        Ok(Command::Msg(cmd)) => send(cookieshell::cli::request(cmd)),
        Ok(Command::Help) => {
            print!("{}", cookieshell::cli::USAGE);
            ExitCode::SUCCESS
        }
        Ok(Command::Doctor { perf }) => cookieshell::doctor::run(perf),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

/// Send one control request; a missing shell exits 3, other failures exit 2.
fn send(request: cookieshell::ipc::server::Request) -> ExitCode {
    match cookieshell::cli::send(&request) {
        Ok(Response::Ok) => ExitCode::SUCCESS,
        Ok(Response::Err(message)) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Err(CliError::NotRunning) => {
            eprintln!("cookieshell is not running");
            ExitCode::from(3)
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
