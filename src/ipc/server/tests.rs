//! Wire shapes and socket lifecycle tests for the control socket.

use super::*;
use futures::StreamExt;
use std::os::unix::fs::PermissionsExt;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

#[test]
fn request_wire_shapes() {
    let cases = [
        (Request::Desktop("next".into()), r#"{"Desktop":"next"}"#),
        (
            Request::ToggleIsland(Some("system".into())),
            r#"{"ToggleIsland":"system"}"#,
        ),
        (Request::ToggleIsland(None), r#"{"ToggleIsland":null}"#),
        (Request::Reload, r#""Reload""#),
        (Request::Quit, r#""Quit""#),
    ];
    for (request, json) in cases {
        assert_eq!(serde_json::to_string(&request).unwrap(), json);
        assert_eq!(serde_json::from_str::<Request>(json).unwrap(), request);
    }
}

#[test]
fn response_wire_shapes() {
    assert_eq!(
        serde_json::to_string(&Response::Ok).unwrap(),
        r#"{"Ok":"Ok"}"#
    );
    assert_eq!(
        serde_json::to_string(&Response::Err("bad request".into())).unwrap(),
        r#"{"Err":"bad request"}"#
    );
    assert_eq!(
        serde_json::from_str::<Response>(r#"{"Ok":"Ok"}"#).unwrap(),
        Response::Ok
    );
    assert_eq!(
        serde_json::from_str::<Response>(r#"{"Err":"nope"}"#).unwrap(),
        Response::Err("nope".into())
    );
    assert!(serde_json::from_str::<Response>(r#""Ok""#).is_err());
}

#[test]
fn bind_replaces_a_stale_socket_with_mode_0600() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ipc.sock");
    let stale = std::os::unix::net::UnixListener::bind(&path).unwrap();
    drop(stale);
    let listener = bind(&path).unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    drop(listener);
}

#[test]
fn bind_refuses_a_live_instance() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ipc.sock");
    let _live = std::os::unix::net::UnixListener::bind(&path).unwrap();
    assert!(matches!(
        bind(&path),
        Err(ServerError::AlreadyRunning { .. })
    ));
}

#[test]
fn bind_refuses_to_delete_a_non_socket_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ipc.sock");
    std::fs::write(&path, b"keep me").unwrap();
    assert!(matches!(bind(&path), Err(ServerError::NotASocket { .. })));
    assert_eq!(std::fs::read(&path).unwrap(), b"keep me");
}

#[tokio::test]
async fn malformed_line_gets_err_reply_and_stream_continues() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ipc.sock");
    let listener = tokio::net::UnixListener::bind(&path).unwrap();
    let server = tokio::spawn(async move {
        let mut stream = Box::pin(serve(listener));
        stream.next().await
    });

    let mut bad = tokio::net::UnixStream::connect(&path).await.unwrap();
    bad.write_all(b"not json\n").await.unwrap();
    let reply = tokio::time::timeout(std::time::Duration::from_secs(1), async {
        let mut reply = String::new();
        BufReader::new(&mut bad)
            .read_line(&mut reply)
            .await
            .unwrap();
        reply
    })
    .await
    .unwrap();
    assert_eq!(reply.trim(), r#"{"Err":"bad request"}"#);
    drop(bad);

    let mut good = tokio::net::UnixStream::connect(&path).await.unwrap();
    good.write_all(b"\"Reload\"\n").await.unwrap();
    let mut reply = String::new();
    BufReader::new(&mut good)
        .read_line(&mut reply)
        .await
        .unwrap();
    assert_eq!(reply.trim(), r#"{"Ok":"Ok"}"#);

    assert_eq!(server.await.unwrap(), Some(Request::Reload));
}
