//! Command-line interface: `cookieshell` with no arguments runs the shell,
//! `msg` sends a control message to a running instance, `doctor` prints status.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::time::Duration;

use crate::ipc::server::{Request, Response, socket_path};

/// How long `msg` waits for the running shell to answer.
const REPLY_TIMEOUT: Duration = Duration::from_secs(1);

/// Top-level command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Run,
    Msg(MsgCmd),
    /// `--help` / `-h`.
    Help,
    /// `doctor`, optionally with the `--perf` sample.
    Doctor {
        perf: bool,
    },
}

/// Control message for the running shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MsgCmd {
    Desktop(String),
    ToggleIsland(Option<String>),
    Reload,
    Quit,
}

/// Invalid command line or failed control request.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CliError {
    /// The arguments do not form a valid command.
    #[error("{0}")]
    Usage(String),
    /// No cookieshell instance is listening on the IPC socket.
    #[error("cookieshell is not running")]
    NotRunning,
    /// The request could not be delivered or the reply was unusable.
    #[error("{0}")]
    Ipc(String),
}

/// Help text printed by `cookieshell --help`.
pub const USAGE: &str = "\
CookieShell: bar and panel for driftwm

Usage:
  cookieshell                    run the shell
  cookieshell msg <command>      control a running shell
  cookieshell doctor [--perf]    print the checklist (and a perf sample)
  cookieshell --help             show this help

msg commands:
  desktop <next|prev|name|1..N>  switch desktop
  toggle-island [tab]            open or close the panel
  reload                         reload the config
  quit                           close the shell
";

/// Parse the arguments after the program name.
pub fn parse(args: &[String]) -> Result<Command, CliError> {
    let mut args = args.iter().map(String::as_str);
    match args.next() {
        None => Ok(Command::Run),
        Some("--help" | "-h") => Ok(Command::Help),
        Some("doctor") => parse_doctor(&mut args),
        Some("msg") => parse_msg(&mut args),
        Some(other) => Err(CliError::Usage(format!("unknown command: {other}"))),
    }
}

/// `doctor` with no argument keeps the plain checklist.
fn parse_doctor<'a>(args: &mut impl Iterator<Item = &'a str>) -> Result<Command, CliError> {
    match args.next() {
        None => Ok(Command::Doctor { perf: false }),
        Some("--perf") => match args.next() {
            None => Ok(Command::Doctor { perf: true }),
            Some(other) => Err(CliError::Usage(format!(
                "doctor: unexpected argument: {other}"
            ))),
        },
        Some(other) => Err(CliError::Usage(format!("doctor: unknown flag: {other}"))),
    }
}

fn parse_msg<'a>(args: &mut impl Iterator<Item = &'a str>) -> Result<Command, CliError> {
    match args.next() {
        Some("desktop") => args
            .next()
            .map(|name| Command::Msg(MsgCmd::Desktop(name.to_owned())))
            .ok_or_else(|| CliError::Usage("msg desktop: missing desktop name".to_owned())),
        Some("toggle-island") => Ok(Command::Msg(MsgCmd::ToggleIsland(
            args.next().map(str::to_owned),
        ))),
        Some("reload") => Ok(Command::Msg(MsgCmd::Reload)),
        Some("quit") => Ok(Command::Msg(MsgCmd::Quit)),
        Some(other) => Err(CliError::Usage(format!("unknown msg: {other}"))),
        None => Err(CliError::Usage("msg: missing subcommand".to_owned())),
    }
}

/// Convert a parsed `msg` command into its wire request.
pub fn request(cmd: MsgCmd) -> Request {
    match cmd {
        MsgCmd::Desktop(name) => Request::Desktop(name),
        MsgCmd::ToggleIsland(tab) => Request::ToggleIsland(tab),
        MsgCmd::Reload => Request::Reload,
        MsgCmd::Quit => Request::Quit,
    }
}

/// Send `req` to the running shell and wait for its reply.
pub fn send(req: &Request) -> Result<Response, CliError> {
    let path = socket_path().ok_or(CliError::NotRunning)?;
    send_to(&path, req)
}

/// Send one request line to `path` and read one reply line.
fn send_to(path: &Path, req: &Request) -> Result<Response, CliError> {
    let mut stream = std::os::unix::net::UnixStream::connect(path).map_err(connect_error)?;
    stream
        .set_read_timeout(Some(REPLY_TIMEOUT))
        .map_err(ipc_error)?;
    stream
        .set_write_timeout(Some(REPLY_TIMEOUT))
        .map_err(ipc_error)?;
    let line = serde_json::to_string(req).map_err(|error| CliError::Ipc(error.to_string()))?;
    stream
        .write_all(line.as_bytes())
        .and_then(|()| stream.write_all(b"\n"))
        .map_err(ipc_error)?;
    let mut reply = String::new();
    BufReader::new(stream)
        .read_line(&mut reply)
        .map_err(ipc_error)?;
    if reply.is_empty() {
        return Err(CliError::Ipc(
            "cookieshell closed the connection without replying".to_owned(),
        ));
    }
    serde_json::from_str(reply.trim())
        .map_err(|error| CliError::Ipc(format!("invalid reply from cookieshell: {error}")))
}

fn connect_error(error: std::io::Error) -> CliError {
    match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused => {
            CliError::NotRunning
        }
        _ => CliError::Ipc(format!("cannot connect to cookieshell: {error}")),
    }
}

fn ipc_error(error: std::io::Error) -> CliError {
    match error.kind() {
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => {
            CliError::Ipc("cookieshell did not answer within 1s".to_owned())
        }
        _ => CliError::Ipc(error.to_string()),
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
    fn parses_help() {
        assert_eq!(parse(&["--help".into()]).unwrap(), Command::Help);
        assert_eq!(parse(&["-h".into()]).unwrap(), Command::Help);
    }

    #[test]
    fn rejects_unknown_subcommand() {
        assert!(parse(&["wat".into()]).is_err());
    }

    #[test]
    fn parses_doctor() {
        assert_eq!(
            parse(&["doctor".into()]).unwrap(),
            Command::Doctor { perf: false }
        );
    }

    #[test]
    fn parses_doctor_perf() {
        assert_eq!(
            parse(&["doctor".into(), "--perf".into()]).unwrap(),
            Command::Doctor { perf: true }
        );
        assert!(parse(&["doctor".into(), "--perf".into(), "x".into()]).is_err());
        assert!(parse(&["doctor".into(), "--wat".into()]).is_err());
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

    #[test]
    fn request_round_trips_over_socket() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ipc.sock");
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = String::new();
            std::io::BufReader::new(&mut stream)
                .read_line(&mut buf)
                .unwrap();
            assert_eq!(buf.trim(), r#"{"ToggleIsland":"system"}"#);
            stream.write_all(b"{\"Ok\":\"Ok\"}\n").unwrap();
        });
        let resp = send_to(&path, &Request::ToggleIsland(Some("system".into()))).unwrap();
        handle.join().unwrap();
        assert_eq!(resp, Response::Ok);
    }

    #[test]
    fn missing_socket_is_not_running() {
        let dir = tempfile::tempdir().unwrap();
        let error = send_to(&dir.path().join("absent.sock"), &Request::Reload).unwrap_err();
        assert_eq!(error, CliError::NotRunning);
    }

    #[test]
    fn malformed_reply_is_an_ipc_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ipc.sock");
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(b"garbage\n").unwrap();
        });
        let error = send_to(&path, &Request::Reload).unwrap_err();
        assert!(matches!(error, CliError::Ipc(_)), "{error:?}");
        handle.join().unwrap();
    }
}
