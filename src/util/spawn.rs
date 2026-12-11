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

/// `$TERMINAL -e sh -c command`, or `alacritty -e sh -c command` when unset.
///
/// The command goes through `sh -c` so a multi-word command such as
/// `sudo pacman -Syu` reaches the shell instead of being exec'd as one argv
/// element.
///
/// shortcut: the terminal string is split on whitespace only, so quoted paths
/// with spaces are not supported, and `$TERMINAL` must be a terminal whose `-e`
/// takes a program plus its arguments (`alacritty`, `kitty`, `foot`, `xterm`,
/// `st`). Terminals whose `-e` takes one shell string (`gnome-terminal`,
/// `xfce4-terminal`) need per-terminal flags; upgrade if such a user appears.
pub fn terminal_argv(terminal: Option<&str>, command: &str) -> Vec<String> {
    let terminal = terminal
        .map(str::trim)
        .filter(|terminal| !terminal.is_empty())
        .unwrap_or("alacritty");
    let mut argv: Vec<String> = terminal.split_whitespace().map(str::to_owned).collect();
    argv.push("-e".to_owned());
    argv.push("sh".to_owned());
    argv.push("-c".to_owned());
    argv.push(command.to_owned());
    argv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_argv_honors_the_environment() {
        assert_eq!(
            terminal_argv(Some("kitty"), "btop"),
            ["kitty", "-e", "sh", "-c", "btop"]
        );
    }

    #[test]
    fn terminal_argv_keeps_terminal_flags() {
        assert_eq!(
            terminal_argv(Some("kitty --single-instance"), "btop"),
            ["kitty", "--single-instance", "-e", "sh", "-c", "btop"]
        );
    }

    #[test]
    fn terminal_argv_handles_padded_input() {
        assert_eq!(
            terminal_argv(Some("  kitty   --single-instance  "), "btop"),
            ["kitty", "--single-instance", "-e", "sh", "-c", "btop"]
        );
    }

    #[test]
    fn terminal_argv_falls_back_to_alacritty() {
        assert_eq!(
            terminal_argv(None, "btop"),
            ["alacritty", "-e", "sh", "-c", "btop"]
        );
        assert_eq!(
            terminal_argv(Some("  "), "btop"),
            ["alacritty", "-e", "sh", "-c", "btop"]
        );
    }

    #[test]
    fn terminal_argv_runs_multi_word_commands_through_sh() {
        assert_eq!(
            terminal_argv(Some("kitty"), "sudo pacman -Syu"),
            ["kitty", "-e", "sh", "-c", "sudo pacman -Syu"]
        );
    }

    #[test]
    fn missing_program_is_an_error() {
        assert!(spawn_detached("/nonexistent-cookieshell-test", &[]).is_err());
    }
}
