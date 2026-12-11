//! `subscribe` event stream and line parser.

use crate::ipc::proto::StateSnapshot;

/// Parse one `subscribe` event (`{"State":{...}}`) or `state` reply
/// (`{"Ok":{"State":{...}}}`); anything else yields `None`.
pub fn parse_event(line: &str) -> Option<StateSnapshot> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    let state = value
        .get("State")
        .or_else(|| value.get("Ok")?.get("State"))?;
    serde_json::from_value(state.clone()).ok()
}

/// Placeholder for the iced event stream; Task 6 fills in the body.
pub fn subscription<Message>() -> iced::Subscription<Message> {
    iced::Subscription::none()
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

    #[test]
    fn subscription_stub_is_empty() {
        assert_eq!(subscription::<()>().units(), 0);
    }
}
