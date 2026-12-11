//! driftwm IPC client: connect, send one request line, read one reply line.

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

/// A single request must be answered within this window.
/// shortcut: fixed 2 s, no retry here; Task 6 owns reconnect/backoff.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

/// Why a request to driftwm failed.
#[derive(Debug, thiserror::Error)]
pub enum IpcError {
    #[error("cannot connect to {}: {source}", path.display())]
    Connect {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("driftwm did not answer within {}s", REQUEST_TIMEOUT.as_secs())]
    Timeout,
    #[error("driftwm connection failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("driftwm closed the connection before replying")]
    Closed,
    #[error("driftwm rejected the request: {0}")]
    Remote(String),
}

/// A driftwm IPC endpoint.
#[derive(Debug, Clone)]
pub struct DriftwmClient {
    path: PathBuf,
}

impl DriftwmClient {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Send `json` as one line and return the reply line.
    pub async fn request(&self, json: &str) -> Result<String, IpcError> {
        let exchange = async {
            let mut stream =
                tokio::net::UnixStream::connect(&self.path)
                    .await
                    .map_err(|source| IpcError::Connect {
                        path: self.path.clone(),
                        source,
                    })?;
            stream.write_all(json.as_bytes()).await?;
            stream.write_all(b"\n").await?;
            let mut line = String::new();
            tokio::io::BufReader::new(stream)
                .read_line(&mut line)
                .await?;
            if line.is_empty() {
                return Err(IpcError::Closed);
            }
            Ok(line)
        };
        let line = tokio::time::timeout(REQUEST_TIMEOUT, exchange)
            .await
            .map_err(|_| IpcError::Timeout)??;
        reject_remote_error(&line)?;
        Ok(line)
    }

    /// `{"Camera":[x,y]}`: move the camera to a canvas position.
    pub async fn set_camera(&self, x: f64, y: f64) -> Result<(), IpcError> {
        self.request(&serde_json::json!({ "Camera": [x, y] }).to_string())
            .await
            .map(|_| ())
    }

    /// `{"Zoom":z}`: set the canvas zoom factor.
    pub async fn set_zoom(&self, z: f64) -> Result<(), IpcError> {
        self.request(&serde_json::json!({ "Zoom": z }).to_string())
            .await
            .map(|_| ())
    }
}

/// Map a `{"Err": "message"}` reply to [`IpcError::Remote`]; other replies pass.
fn reject_remote_error(line: &str) -> Result<(), IpcError> {
    let Ok(serde_json::Value::Object(reply)) = serde_json::from_str(line) else {
        return Ok(());
    };
    match reply.get("Err") {
        Some(serde_json::Value::String(message)) => Err(IpcError::Remote(message.clone())),
        Some(other) => Err(IpcError::Remote(other.to_string())),
        None => Ok(()),
    }
}

/// Socket of the driftwm instance on the current Wayland display.
pub fn socket_path() -> Option<PathBuf> {
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").ok()?;
    let display = std::env::var("WAYLAND_DISPLAY").ok();
    socket_path_from(&runtime_dir, display.as_deref())
}

/// `$runtime_dir/driftwm/ipc-$display.sock`; needs both values to be non-empty.
pub fn socket_path_from(runtime_dir: &str, wayland_display: Option<&str>) -> Option<PathBuf> {
    let display = wayland_display.filter(|display| !display.is_empty())?;
    if runtime_dir.is_empty() {
        return None;
    }
    Some(
        Path::new(runtime_dir)
            .join("driftwm")
            .join(format!("ipc-{display}.sock")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt};

    #[test]
    fn socket_path_needs_wayland_display() {
        let p = socket_path_from("/run/user/1000", Some("wayland-1"));
        assert_eq!(
            p.unwrap().to_string_lossy(),
            "/run/user/1000/driftwm/ipc-wayland-1.sock"
        );
        assert!(socket_path_from("/run/user/1000", None).is_none());
        assert!(socket_path_from("/run/user/1000", Some("")).is_none());
        assert!(socket_path_from("", Some("wayland-1")).is_none());
    }

    #[tokio::test]
    async fn request_sends_one_line_and_reads_one_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ipc.sock");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut reader = tokio::io::BufReader::new(&mut stream);
            let mut line = String::new();
            reader.read_line(&mut line).await.unwrap();
            assert_eq!(line, "{\"Zoom\":2.0}\n");
            stream.write_all(b"{\"Ok\":null}\n").await.unwrap();
        });
        let client = DriftwmClient::new(path);
        let reply = client.request("{\"Zoom\":2.0}").await.unwrap();
        assert_eq!(reply.trim_end(), "{\"Ok\":null}");
        server.await.unwrap();
    }

    #[tokio::test]
    async fn err_reply_becomes_remote_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ipc.sock");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut reader = tokio::io::BufReader::new(&mut stream);
            let mut line = String::new();
            reader.read_line(&mut line).await.unwrap();
            stream
                .write_all(b"{\"Err\":\"unknown request\"}\n")
                .await
                .unwrap();
        });
        let client = DriftwmClient::new(path);
        match client.request("{\"Nope\":1}").await {
            Err(IpcError::Remote(message)) => assert_eq!(message, "unknown request"),
            other => panic!("expected Remote, got {other:?}"),
        }
        server.await.unwrap();
    }

    #[tokio::test]
    async fn silent_server_times_out() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ipc.sock");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let server = tokio::spawn(async move {
            let (_stream, _) = listener.accept().await.unwrap();
            tokio::time::sleep(Duration::from_secs(10)).await;
        });
        let client = DriftwmClient::new(path);
        match client.request("{\"Zoom\":1.0}").await {
            Err(IpcError::Timeout) => {}
            other => panic!("expected Timeout, got {other:?}"),
        }
        server.abort();
    }

    #[tokio::test]
    async fn missing_socket_is_a_connect_error() {
        let dir = tempfile::tempdir().unwrap();
        let client = DriftwmClient::new(dir.path().join("absent.sock"));
        match client.request("{\"Zoom\":1.0}").await {
            Err(IpcError::Connect { .. }) => {}
            other => panic!("expected Connect, got {other:?}"),
        }
    }
}
