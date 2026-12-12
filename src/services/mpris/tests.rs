use super::*;
use std::time::Duration;
use zbus::zvariant::Value;

fn value<T: Into<Value<'static>>>(value: T) -> OwnedValue {
    OwnedValue::try_from(value.into()).unwrap()
}

fn pairs(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn maps_metadata_keys() {
    let pairs = vec![
        ("xesam:title".into(), "Song".into()),
        ("xesam:artist".into(), "Band".into()),
        ("xesam:album".into(), "Record".into()),
        ("mpris:artUrl".into(), "file:///tmp/a.png".into()),
    ];
    let (title, artist, album, art) = track_from_pairs(&pairs);
    assert_eq!(
        (title.as_str(), artist.as_str(), album.as_str()),
        ("Song", "Band", "Record")
    );
    assert_eq!(art.as_deref(), Some("/tmp/a.png"));
}

#[test]
fn position_interpolates_only_while_playing() {
    let base = Instant::now();
    let later = base + Duration::from_millis(1500);
    assert_eq!(interpolate_position(10_000, base, true, later), 11_500);
    assert_eq!(interpolate_position(10_000, base, false, later), 10_000);
}

#[test]
fn position_never_passes_the_track_length() {
    let base = Instant::now();
    let later = base + Duration::from_secs(30);
    let position = interpolate_position(10_000, base, true, later);
    assert_eq!(clamp_position(position, Some(12_000)), 12_000);
    assert_eq!(clamp_position(position, None), 40_000);
    assert_eq!(clamp_position(5_000, Some(12_000)), 5_000);
}

#[test]
fn position_saturates_instead_of_overflowing() {
    let base = Instant::now();
    let later = base + Duration::from_secs(1);
    assert_eq!(
        interpolate_position(u64::MAX - 5, base, true, later),
        u64::MAX
    );
}

#[test]
fn decodes_artist_arrays_and_lengths_from_zvariant() {
    let metadata: HashMap<String, OwnedValue> = HashMap::from([
        ("xesam:title".to_owned(), value("Song")),
        (
            "xesam:artist".to_owned(),
            value(vec!["One".to_owned(), "Two".to_owned()]),
        ),
        ("xesam:album".to_owned(), value("Record")),
        (
            "mpris:artUrl".to_owned(),
            value("https://example.test/a.png"),
        ),
        ("mpris:length".to_owned(), value(185_000_000i64)),
    ]);
    let pairs = metadata_pairs(&metadata);
    let (title, artist, album, art) = track_from_pairs(&pairs);
    assert_eq!(title, "Song");
    assert_eq!(artist, "One, Two");
    assert_eq!(album, "Record");
    assert_eq!(art.as_deref(), Some("https://example.test/a.png"));
    assert_eq!(length_from_pairs(&pairs), Some(185_000));
}

#[test]
fn missing_metadata_keys_are_empty() {
    let metadata = HashMap::new();
    let decoded = metadata_pairs(&metadata);
    let (title, artist, album, art) = track_from_pairs(&decoded);
    assert_eq!(
        (title, artist, album),
        (String::new(), String::new(), String::new())
    );
    assert_eq!(art, None);
    assert_eq!(length_from_pairs(&decoded), None);
    assert_eq!(length_from_pairs(&pairs(&[("mpris:length", "-5")])), None);
    assert_eq!(length_from_pairs(&pairs(&[("mpris:length", "wat")])), None);
}

#[test]
fn file_urls_are_percent_decoded() {
    let file = pairs(&[("mpris:artUrl", "file:///home/me/a%20b/cover%2B.png")]);
    let (_, _, _, art) = track_from_pairs(&file);
    assert_eq!(art.as_deref(), Some("/home/me/a b/cover+.png"));
    let http = pairs(&[("mpris:artUrl", "https://example.test/a%20b.png")]);
    let (_, _, _, art) = track_from_pairs(&http);
    assert_eq!(art.as_deref(), Some("https://example.test/a%20b.png"));
}

#[test]
fn art_cache_keys_are_stable_and_distinct() {
    let first = art_cache_key("https://example.test/a.png");
    assert_eq!(first, art_cache_key("https://example.test/a.png"));
    assert_ne!(first, art_cache_key("https://example.test/b.png"));
    assert_eq!(first.len(), 64);
    assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn seek_math_clamps_to_forward_motion() {
    // Half of a two-minute track from 30 s: +30 s, in microseconds.
    assert_eq!(seek_delta_us(0.5, 30_000, 120_000), 30_000_000);
    // Clicking behind the current position is ignored, not a rewind.
    assert_eq!(seek_delta_us(0.1, 30_000, 120_000), 0);
    assert_eq!(seek_delta_us(f32::NAN, 30_000, 120_000), 0);
    assert_eq!(seek_delta_us(2.0, 0, 120_000), 120_000_000);
}

#[test]
fn filters_bus_names_and_prefers_a_playing_player() {
    let names = vec![
        "org.freedesktop.DBus".to_owned(),
        "org.mpris.MediaPlayer2.playerctld".to_owned(),
        "org.mpris.MediaPlayer2.spotify".to_owned(),
        "org.mpris.MediaPlayer2.mpv".to_owned(),
    ];
    let filtered: Vec<&str> = player_names(&names)
        .into_iter()
        .map(String::as_str)
        .collect();
    assert_eq!(
        filtered,
        vec![
            "org.mpris.MediaPlayer2.spotify",
            "org.mpris.MediaPlayer2.mpv"
        ]
    );

    let players = vec![
        (
            "org.mpris.MediaPlayer2.spotify".to_owned(),
            Playback::Paused,
        ),
        ("org.mpris.MediaPlayer2.mpv".to_owned(), Playback::Playing),
    ];
    assert_eq!(
        pick_player(&players).map(String::as_str),
        Some("org.mpris.MediaPlayer2.mpv")
    );
    let paused = vec![(
        "org.mpris.MediaPlayer2.spotify".to_owned(),
        Playback::Paused,
    )];
    assert_eq!(
        pick_player(&paused).map(String::as_str),
        Some("org.mpris.MediaPlayer2.spotify")
    );
    assert_eq!(pick_player(&[]), None);
}

#[test]
fn playback_status_maps_to_the_enum() {
    assert_eq!(Playback::from_status("Playing"), Playback::Playing);
    assert_eq!(Playback::from_status("Paused"), Playback::Paused);
    assert_eq!(Playback::from_status("Stopped"), Playback::Stopped);
    assert_eq!(Playback::from_status("wat"), Playback::Stopped);
    assert!(Playback::Playing.is_playing());
    assert!(!Playback::Paused.is_playing());
}
