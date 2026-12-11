#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

fn main() -> std::process::ExitCode {
    match cookieshell::cli::parse(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(cookieshell::cli::Command::Run) => {
            cookieshell::util::logging::init();
            let (cfg, warnings) =
                cookieshell::config::load_or_default(&cookieshell::config::path());
            for warning in warnings {
                eprintln!("{warning}");
            }
            match cookieshell::app::run(cfg) {
                Ok(()) => std::process::ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    std::process::ExitCode::FAILURE
                }
            }
        }
        Ok(_) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(2)
        }
    }
}
