//! Detached child processes that outlive the click that spawned them.

use std::io;
use std::process::{Command, Stdio};

/// Spawn `program` with no inherited stdio and reap it in a detached thread.
///
/// The child must not inherit the daemon's stdio: a TUI without a tty exits
/// immediately, and an unreaped child would stay a zombie for the daemon's
/// lifetime.
pub fn spawn_detached(program: &str, args: &[&str]) -> io::Result<()> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

/// Spawn `command` inside the user's terminal, falling back to `alacritty`.
pub fn spawn_terminal(command: &str) -> io::Result<()> {
    let terminal = std::env::var("TERMINAL").ok();
    let argv = terminal_argv(terminal.as_deref(), command);
    let Some((program, args)) = argv.split_first() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty terminal command",
        ));
    };
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    spawn_detached(program, &args)
}

/// `$TERMINAL -e command`, or `alacritty -e command` when unset or blank.
pub fn terminal_argv(terminal: Option<&str>, command: &str) -> Vec<String> {
    let terminal = terminal
        .filter(|terminal| !terminal.trim().is_empty())
        .unwrap_or("alacritty");
    vec![terminal.to_owned(), "-e".to_owned(), command.to_owned()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_argv_honors_the_environment() {
        assert_eq!(
            terminal_argv(Some("kitty"), "btop"),
            ["kitty", "-e", "btop"]
        );
    }

    #[test]
    fn terminal_argv_falls_back_to_alacritty() {
        assert_eq!(terminal_argv(None, "btop"), ["alacritty", "-e", "btop"]);
        assert_eq!(
            terminal_argv(Some("  "), "btop"),
            ["alacritty", "-e", "btop"]
        );
    }

    #[test]
    fn missing_program_is_an_error() {
        assert!(spawn_detached("/nonexistent-cookieshell-test", &[]).is_err());
    }
}
