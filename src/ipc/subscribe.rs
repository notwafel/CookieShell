//! `subscribe` event stream and line parser.

use std::path::PathBuf;
use std::time::Duration;

use futures::stream::{self, Stream};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::UnixStream;

use crate::app::Message;
use crate::ipc::client::socket_path;
use crate::ipc::proto::StateSnapshot;

/// Wait before reconnecting after a connect or read failure.
const RETRY: Duration = Duration::from_secs(2);

/// The request that turns a connection into a live event feed.
const SUBSCRIBE_REQUEST: &str = "\"Subscribe\"\n";

/// Parse one `subscribe` event (`{"State":{...}}`) or `state` reply
/// (`{"Ok":{"State":{...}}}`); anything else yields `None`.
pub fn parse_event(line: &str) -> Option<StateSnapshot> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let state = value
        .get("State")
        .or_else(|| value.get("Ok")?.get("State"))?;
    serde_json::from_value(state.clone()).ok()
}

/// Live driftwm feed; reconnects after errors and never panics.
// shortcut: no 30 Hz coalescing yet; add it only if window drags cause excessive redraws.
pub fn subscription() -> iced::Subscription<Message> {
    iced::Subscription::run(stream)
}

fn stream() -> impl Stream<Item = Message> {
    stream::unfold(Feed::new(), |mut feed| async move {
        let message = feed.next().await;
        Some((message, feed))
    })
}

struct Feed {
    reader: Option<Lines<BufReader<UnixStream>>>,
    path: Option<PathBuf>,
    retry: bool,
}

impl Feed {
    fn new() -> Self {
        Self {
            reader: None,
            path: socket_path(),
            retry: false,
        }
    }

    #[cfg(test)]
    fn at(path: PathBuf) -> Self {
        Self {
            reader: None,
            path: Some(path),
            retry: false,
        }
    }

    async fn next(&mut self) -> Message {
        if self.retry {
            self.retry = false;
            tokio::time::sleep(RETRY).await;
        }
        loop {
            if self.reader.is_none() {
                match connect(self.path.as_deref()).await {
                    Some(reader) => self.reader = Some(reader),
                    None => {
                        tracing::warn!("driftwm feed offline; retrying");
                        self.retry = true;
                        return Message::DriftwmOffline;
                    }
                }
            }
            let Some(reader) = self.reader.as_mut() else {
                continue;
            };
            match reader.next_line().await {
                Ok(Some(line)) => {
                    if let Some(snapshot) = parse_event(&line) {
                        return Message::Driftwm(snapshot);
                    }
                }
                Ok(None) => {
                    self.reader = None;
                    self.retry = true;
                    tracing::warn!("driftwm closed the subscribe connection; retrying");
                    return Message::DriftwmOffline;
                }
                Err(error) => {
                    self.reader = None;
                    self.retry = true;
                    tracing::warn!(%error, "driftwm feed read failed; retrying");
                    return Message::DriftwmOffline;
                }
            }
        }
    }
}

async fn connect(path: Option<&std::path::Path>) -> Option<Lines<BufReader<UnixStream>>> {
    let path = path?;
    let mut stream = match UnixStream::connect(path).await {
        Ok(stream) => stream,
        Err(error) => {
            tracing::warn!(%error, path = %path.display(), "cannot connect to driftwm");
            return None;
        }
    };
    if let Err(error) = stream.write_all(SUBSCRIBE_REQUEST.as_bytes()).await {
        tracing::warn!(%error, "cannot subscribe to driftwm");
        return None;
    }
    Some(BufReader::new(stream).lines())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_subscribe_event_line() {
        let line = r#"{"State":{"camera":[-960.0,-600.0],"zoom":1.0,"layout":"English (US)","layout_short":"us","windows":[{"id":3,"app_id":"foot","title":"~","position":[0,0],"size":[800,480],"is_focused":true,"is_widget":false,"suspended":false,"mode":"Normal","pid":4242}],"outputs":[{"name":"DP-1","camera":[0,0],"zoom":1.0,"size":[2560,1440],"active":true,"active_bookmark":null}]}}"#;
        let s = parse_event(line).unwrap();
        assert_eq!(s.windows[0].app_id, "foot");
        assert_eq!(s.windows[0].id, 3);
        assert_eq!(s.windows[0].pid, 4242);
        assert_eq!(s.windows[0].position, [0.0, 0.0]);
        assert_eq!(s.windows[0].size, [800.0, 480.0]);
        assert_eq!(s.outputs[0].name, "DP-1");
        assert_eq!(s.zoom, Some(1.0));
        assert_eq!(s.layout.as_deref(), Some("English (US)"));
        assert_eq!(s.layout_short.as_deref(), Some("us"));
    }

    #[test]
    fn tolerates_unknown_and_missing_fields() {
        let line = r#"{"State":{"camera":null,"future_field":42,"windows":[]}}"#;
        let s = parse_event(line).unwrap();
        assert!(s.outputs.is_empty());
        assert!(s.fullscreen.is_none());
        assert!(s.zoom.is_none());
    }

    #[test]
    fn parses_ok_state_reply() {
        let line = r#"{"Ok":{"State":{"camera":[0.0,0.0],"zoom":2.0,"windows":[]}}}"#;
        let s = parse_event(line).unwrap();
        assert_eq!(s.camera, Some([0.0, 0.0]));
        assert_eq!(s.zoom, Some(2.0));
    }

    #[test]
    fn rejects_non_state_lines() {
        assert!(parse_event(r#"{"Ok":null}"#).is_none());
        assert!(parse_event("not json").is_none());
        assert!(parse_event(r#"{"State":"nope"}"#).is_none());
    }

    #[test]
    fn parses_full_fixture_state() {
        let line = format!(
            r#"{{"State":{}}}"#,
            include_str!("../../tests/fixtures/state.json")
        );
        let s = parse_event(&line).unwrap();
        assert_eq!(s.windows.len(), 2);
        assert!(s.windows[1].is_widget);
        assert_eq!(s.outputs[0].size, [2560.0, 1440.0]);
        assert_eq!(s.fullscreen.as_ref().map(|f| f.id), Some(3));
        assert_eq!(s.pinned[0].pid, 5000);
        assert_eq!(s.active_bookmark.as_deref(), Some("work"));
    }

    #[tokio::test]
    async fn feed_subscribes_and_parses_first_state() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ipc.sock");
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = String::new();
            BufReader::new(&mut stream)
                .read_line(&mut request)
                .await
                .unwrap();
            assert_eq!(request, SUBSCRIBE_REQUEST);
            stream
                .write_all(b"{\"State\":{\"windows\":[]}}\n")
                .await
                .unwrap();
        });

        let mut feed = Feed::at(path);
        assert!(matches!(feed.next().await, Message::Driftwm(_)));
        server.await.unwrap();
    }
}
