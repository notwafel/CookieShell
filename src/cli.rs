//! Command-line interface: `cookieshell` with no arguments runs the shell,
//! `msg` sends a control message to a running instance, `doctor` prints status.

/// Top-level command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Run,
    Msg(MsgCmd),
    Doctor,
}

/// Control message for the running shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MsgCmd {
    Desktop(String),
    ToggleIsland(Option<String>),
    Reload,
    Quit,
}

/// Invalid command line.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct CliError(String);

/// Parse the arguments after the program name.
pub fn parse(args: &[String]) -> Result<Command, CliError> {
    let mut args = args.iter().map(String::as_str);
    match args.next() {
        None => Ok(Command::Run),
        Some("doctor") => Ok(Command::Doctor),
        Some("msg") => parse_msg(&mut args),
        Some(other) => Err(CliError(format!("unknown command: {other}"))),
    }
}

fn parse_msg<'a>(args: &mut impl Iterator<Item = &'a str>) -> Result<Command, CliError> {
    match args.next() {
        Some("desktop") => args
            .next()
            .map(|name| Command::Msg(MsgCmd::Desktop(name.to_owned())))
            .ok_or_else(|| CliError("msg desktop: missing desktop name".to_owned())),
        Some("toggle-island") => Ok(Command::Msg(MsgCmd::ToggleIsland(
            args.next().map(str::to_owned),
        ))),
        Some("reload") => Ok(Command::Msg(MsgCmd::Reload)),
        Some("quit") => Ok(Command::Msg(MsgCmd::Quit)),
        Some(other) => Err(CliError(format!("unknown msg: {other}"))),
        None => Err(CliError("msg: missing subcommand".to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_desktop_msg() {
        let cmd = parse(&["msg".into(), "desktop".into(), "next".into()]).unwrap();
        assert_eq!(cmd, Command::Msg(MsgCmd::Desktop("next".into())));
    }

    #[test]
    fn parses_bare_run() {
        assert_eq!(parse(&[]).unwrap(), Command::Run);
    }

    #[test]
    fn rejects_unknown_subcommand() {
        assert!(parse(&["wat".into()]).is_err());
    }

    #[test]
    fn parses_doctor() {
        assert_eq!(parse(&["doctor".into()]).unwrap(), Command::Doctor);
    }

    #[test]
    fn parses_toggle_island_without_tab() {
        assert_eq!(
            parse(&["msg".into(), "toggle-island".into()]).unwrap(),
            Command::Msg(MsgCmd::ToggleIsland(None))
        );
    }

    #[test]
    fn parses_toggle_island_with_tab() {
        assert_eq!(
            parse(&["msg".into(), "toggle-island".into(), "music".into()]).unwrap(),
            Command::Msg(MsgCmd::ToggleIsland(Some("music".into())))
        );
    }

    #[test]
    fn parses_reload_and_quit() {
        assert_eq!(
            parse(&["msg".into(), "reload".into()]).unwrap(),
            Command::Msg(MsgCmd::Reload)
        );
        assert_eq!(
            parse(&["msg".into(), "quit".into()]).unwrap(),
            Command::Msg(MsgCmd::Quit)
        );
    }

    #[test]
    fn rejects_msg_without_subcommand() {
        assert!(parse(&["msg".into()]).is_err());
    }

    #[test]
    fn rejects_desktop_without_name() {
        assert!(parse(&["msg".into(), "desktop".into()]).is_err());
    }
}
