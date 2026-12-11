#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

fn main() -> std::process::ExitCode {
    match cookieshell::cli::parse(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(cookieshell::cli::Command::Run) => {
            /* Task 6 wires app::run */
            std::process::ExitCode::SUCCESS
        }
        Ok(_) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(2)
        }
    }
}
