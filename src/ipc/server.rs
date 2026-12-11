//! Our own IPC socket: control requests sent by `cookieshell msg`.
//!
//! One line of JSON per connection: `{"Desktop":"next"}`, `"Reload"`, ...
//! Every valid request is answered `{"Ok":"Ok"}`; a malformed line gets
//! `{"Err":"bad request"}` and the server keeps accepting connections.

use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures::stream::{self, Stream, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};

/// A client that connects and never sends a line is dropped before the
/// 1 s `cookieshell msg` deadline, so a stalled client cannot make the CLI
/// report a failure for a request that later executes.
const CONNECTION_TIMEOUT: Duration = Duration::from_millis(500);
/// Pause before retrying a failed `accept`.
const ACCEPT_RETRY: Duration = Duration::from_millis(100);

/// A control request from `cookieshell msg`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Request {
    Desktop(String),
    ToggleIsland(Option<String>),
    Reload,
    Quit,
}

/// Reply to one request, wire format `{"Ok":"Ok"}` or `{"Err":"message"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Response {
    Ok,
    Err(String),
}

impl Serialize for Response {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeMap;

        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            Self::Ok => map.serialize_entry("Ok", "Ok")?,
            Self::Err(message) => map.serialize_entry("Err", message)?,
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Response {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let reply = std::collections::BTreeMap::<String, String>::deserialize(deserializer)?;
        match (reply.get("Ok"), reply.get("Err")) {
            (Some(_), None) => Ok(Self::Ok),
            (None, Some(message)) => Ok(Self::Err(message.clone())),
            _ => Err(serde::de::Error::custom(
                r#"expected {"Ok":"Ok"} or {"Err":"message"}"#,
            )),
        }
    }
}

/// Why the IPC listener could not be created.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("another cookieshell instance is already listening on {}", path.display())]
    AlreadyRunning { path: PathBuf },
    #[error("{} exists but is not a socket; refusing to replace it", path.display())]
    NotASocket { path: PathBuf },
    #[error("cannot create the IPC socket at {}: {source}", path.display())]
    Bind {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// `$XDG_RUNTIME_DIR/cookieshell.sock`.
pub fn socket_path() -> Option<PathBuf> {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")?;
    if runtime_dir.is_empty() {
        return None;
    }
    Some(Path::new(&runtime_dir).join("cookieshell.sock"))
}

/// Bind the listener; a stale socket file is replaced, a live one is refused.
pub fn bind(path: &Path) -> Result<std::os::unix::net::UnixListener, ServerError> {
    if path.exists() {
        let file_type = std::fs::metadata(path)
            .map_err(|source| ServerError::Bind {
                path: path.into(),
                source,
            })?
            .file_type();
        if !file_type.is_socket() {
            return Err(ServerError::NotASocket { path: path.into() });
        }
        match std::os::unix::net::UnixStream::connect(path) {
            Ok(_) => return Err(ServerError::AlreadyRunning { path: path.into() }),
            Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused => {
                remove_stale(path)?;
            }
            Err(source) => {
                return Err(ServerError::Bind {
                    path: path.into(),
                    source,
                });
            }
        }
    }
    let listener =
        std::os::unix::net::UnixListener::bind(path).map_err(|source| ServerError::Bind {
            path: path.into(),
            source,
        })?;
    listener
        .set_nonblocking(true)
        .map_err(|source| ServerError::Bind {
            path: path.into(),
            source,
        })?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).map_err(|source| {
        ServerError::Bind {
            path: path.into(),
            source,
        }
    })?;
    Ok(listener)
}

fn remove_stale(path: &Path) -> Result<(), ServerError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(ServerError::Bind {
            path: path.into(),
            source,
        }),
    }
}

/// Accept connections and yield the request each one carries.
pub fn serve(listener: UnixListener) -> impl Stream<Item = Request> {
    stream::unfold(listener, |listener| async move {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    if let Some(request) = handle(stream).await {
                        return Some((request, listener));
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "IPC accept failed");
                    tokio::time::sleep(ACCEPT_RETRY).await;
                }
            }
        }
    })
}

/// Answer one connection and return its request, or `None` when malformed.
async fn handle(mut stream: UnixStream) -> Option<Request> {
    let mut line = String::new();
    let read = {
        let mut reader = BufReader::new(&mut stream);
        tokio::time::timeout(CONNECTION_TIMEOUT, reader.read_line(&mut line)).await
    };
    let request = match read {
        Ok(Ok(_)) if !line.trim().is_empty() => serde_json::from_str(line.trim()).ok(),
        _ => None,
    };
    let response = match request {
        Some(_) => Response::Ok,
        None => Response::Err("bad request".to_owned()),
    };
    if let Ok(mut bytes) = serde_json::to_vec(&response) {
        bytes.push(b'\n');
        if let Err(error) = stream.write_all(&bytes).await {
            tracing::warn!(%error, "cannot reply to IPC request");
        }
    }
    request
}

/// The shell's IPC subscription; binds the socket once per app start.
pub fn subscription() -> iced::Subscription<crate::app::Message> {
    iced::Subscription::run(stream)
}

fn stream() -> impl Stream<Item = crate::app::Message> {
    let Some(path) = socket_path() else {
        tracing::warn!("$XDG_RUNTIME_DIR is not set; the IPC socket is disabled");
        return stream::empty::<crate::app::Message>().boxed();
    };
    let listener = match bind(&path) {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, "IPC server disabled");
            return stream::empty::<crate::app::Message>().boxed();
        }
    };
    stream::once(async move { listener })
        .flat_map(|listener| match UnixListener::from_std(listener) {
            Ok(listener) => serve(listener).boxed(),
            Err(error) => {
                tracing::error!(%error, "IPC listener setup failed");
                stream::empty::<Request>().boxed()
            }
        })
        .map(crate::app::Message::Ipc)
        .boxed()
}

#[cfg(test)]
#[path = "server/tests.rs"]
mod tests;
