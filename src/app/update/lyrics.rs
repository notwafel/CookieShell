//! Lyrics: apply a fetched LRC result and keep the state on the current track.

use iced::Task;

use crate::app::{App, Message};
use crate::services::ServiceState;
use crate::services::lyrics;
use crate::util::lrc::LrcLine;

/// Lyrics arrived out of band; a result for a track that already changed is
/// dropped.
pub fn state(
    app: &mut App,
    key: String,
    result: Result<Vec<LrcLine>, lyrics::Error>,
) -> Task<Message> {
    if app.lyrics.track.as_deref() != Some(key.as_str()) {
        return Task::none();
    }
    let offset = app.cfg.modules.music.lyrics_offset_ms;
    let position = match &app.music {
        ServiceState::Ready(player) => player.position_ms,
        ServiceState::Unavailable(_) => 0,
    };
    match result {
        Ok(lines) if !lines.is_empty() => app.lyrics.set_lines(lines, position, offset),
        _ => app.lyrics.fail(),
    }
    Task::none()
}

/// Point the lyrics state at the current track and line.
pub fn sync(app: &mut App) {
    let offset = app.cfg.modules.music.lyrics_offset_ms;
    match &app.music {
        ServiceState::Ready(player) => {
            app.lyrics
                .begin(Some(lyrics::Request::for_player(player).key()));
            app.lyrics.advance(player.position_ms, offset);
        }
        // A transient outage keeps the lines and the attempted marker, like the
        // artwork; the view shows `No track` while the player is gone.
        ServiceState::Unavailable(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_lyrics_for_an_old_track_are_ignored() {
        let mut app = App::new(crate::config::Config::default());
        app.lyrics.begin(Some("new".to_owned()));

        let _ = state(
            &mut app,
            "old".to_owned(),
            Ok(crate::util::lrc::parse_lrc("[00:01.00]old")),
        );
        assert!(app.lyrics.lines.is_empty());

        let _ = state(
            &mut app,
            "new".to_owned(),
            Ok(crate::util::lrc::parse_lrc("[00:01.00]new")),
        );
        assert_eq!(app.lyrics.lines.len(), 1);
        assert!(!app.lyrics.error);
    }

    #[test]
    fn a_failed_fetch_flags_the_empty_state() {
        let mut app = App::new(crate::config::Config::default());
        app.lyrics.begin(Some("track".to_owned()));
        let _ = state(&mut app, "track".to_owned(), Err(lyrics::Error::NotFound));
        assert!(app.lyrics.error);
        assert!(app.lyrics.lines.is_empty());
    }
}
