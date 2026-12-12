use super::*;

#[test]
fn cache_keys_normalize_case_and_whitespace() {
    let first = cache_key("  Song  ", " Band ");
    assert_eq!(first, cache_key("song", "band"));
    assert_eq!(first, cache_key("SONG", "BAND"));
    assert_ne!(first, cache_key("song", "other band"));
    assert_eq!(first.len(), 64);
    assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn cache_path_uses_the_home_cache_directory() {
    let path = cache_path("Song", "Band");
    let name = format!("{}.lrc", cache_key("Song", "Band"));
    assert_eq!(
        path.file_name().and_then(|name| name.to_str()),
        Some(name.as_str())
    );
    assert!(
        path.to_string_lossy()
            .ends_with(&format!(".cache/cookieshell/lyrics/{name}"))
    );
}

#[test]
fn duration_match_accepts_two_seconds_either_way() {
    assert!(within_tolerance(183.0, 185_000));
    assert!(within_tolerance(187.0, 185_000));
    assert!(within_tolerance(185.0, 185_000));
    assert!(!within_tolerance(182.9, 185_000));
    assert!(!within_tolerance(187.1, 185_000));
}

#[test]
fn first_duration_match_skips_results_outside_the_tolerance() {
    let tracks = vec![
        Track {
            synced_lyrics: Some("[00:01.00]wrong".to_owned()),
            duration: 120.0,
        },
        Track {
            synced_lyrics: Some("[00:01.00]right".to_owned()),
            duration: 185.5,
        },
        Track {
            synced_lyrics: Some("[00:01.00]also right".to_owned()),
            duration: 186.0,
        },
    ];
    assert_eq!(first_duration_match(&tracks, 185_000), Some(1));
    assert_eq!(first_duration_match(&tracks, 300_000), None);
    assert_eq!(first_duration_match(&[], 185_000), None);
}

#[test]
fn first_duration_match_skips_plain_only_results() {
    let tracks = vec![
        Track {
            synced_lyrics: None,
            duration: 185.0,
        },
        Track {
            synced_lyrics: Some("   ".to_owned()),
            duration: 186.0,
        },
        Track {
            synced_lyrics: Some("[00:01.00]right".to_owned()),
            duration: 184.0,
        },
    ];
    assert_eq!(first_duration_match(&tracks, 185_000), Some(2));
    assert_eq!(first_synced(&tracks), Some(2));
    assert_eq!(first_synced(&[]), None);
}

#[test]
fn deserializes_the_lrclib_fields_we_need() {
    let body = r#"{"syncedLyrics":"[00:01.00]hi","duration":185.0}"#;
    let track: Track = serde_json::from_str(body).unwrap();
    assert_eq!(track.synced_lyrics.as_deref(), Some("[00:01.00]hi"));
    assert_eq!(track.duration, 185.0);

    let plain: Track = serde_json::from_str(r#"{"duration":12}"#).unwrap();
    assert_eq!(plain.synced_lyrics, None);
}

#[test]
fn request_key_is_the_normalized_track_key() {
    let request = Request {
        title: " Song ".to_owned(),
        artist: "Band".to_owned(),
        album: "Record".to_owned(),
        length_ms: 185_000,
    };
    assert_eq!(request.key(), cache_key("song", "band"));
}

#[tokio::test]
async fn cache_round_trips_through_a_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("track.lrc");
    write_cache(&path, "[00:01.00]hi").await;
    assert_eq!(read_cache(&path).await.as_deref(), Some("[00:01.00]hi"));
    assert!(!dir.path().join("track.lrc.tmp").exists());
    assert_eq!(read_cache(&dir.path().join("missing.lrc")).await, None);
    assert_eq!(read_cache(std::path::Path::new("relative.lrc")).await, None);
}
