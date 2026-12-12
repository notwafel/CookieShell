//! Watcher debounce, path filter and ancestor tests.

use super::*;

#[test]
fn debounce_collapses_bursts() {
    let mut d = Debouncer::new(Duration::from_millis(250));
    let t0 = Instant::now();
    d.push(t0);
    d.push(t0 + Duration::from_millis(100));
    assert!(!d.ready(t0 + Duration::from_millis(300)));
    assert!(d.ready(t0 + Duration::from_millis(360)));
}

#[test]
fn debounce_single_event_waits_for_the_window() {
    let mut d = Debouncer::new(Duration::from_millis(250));
    let t0 = Instant::now();
    d.push(t0);
    assert!(!d.ready(t0 + Duration::from_millis(249)));
    assert!(d.ready(t0 + Duration::from_millis(250)));
}

#[test]
fn debounce_event_after_a_quiet_period_is_ready_at_once() {
    let mut d = Debouncer::new(Duration::from_millis(250));
    let t0 = Instant::now();
    d.push(t0);
    assert!(d.ready(t0 + Duration::from_secs(60)));
}

#[test]
fn filters_events_by_file_name() {
    let config = Path::new("/home/u/.config/cookieshell/config.toml");
    assert!(is_config_path(
        Path::new("/home/u/.config/cookieshell/config.toml"),
        config
    ));
    assert!(!is_config_path(
        Path::new("/home/u/.config/cookieshell/config.toml~"),
        config
    ));
    assert!(!is_config_path(
        Path::new("/home/u/.config/cookieshell/.config.toml.swp"),
        config
    ));
    assert!(!is_config_path(
        Path::new("/home/u/.config/cookieshell/other.toml"),
        config
    ));
}

#[test]
fn existing_ancestor_walks_up_to_the_first_present_path() {
    let path = Path::new("/home/u/.config/cookieshell");
    let exists = |candidate: &Path| candidate == Path::new("/home/u");
    assert_eq!(existing_ancestor(path, exists), PathBuf::from("/home/u"));
    assert_eq!(existing_ancestor(path, |_| true), path);
}

#[test]
fn reloads_for_the_file_or_a_missing_directory_appearing() {
    let config = Path::new("/home/u/.config/cookieshell/config.toml");
    let dir = Path::new("/home/u/.config/cookieshell");
    assert!(is_relevant(config, config, dir));
    assert!(is_relevant(dir, config, dir));
    assert!(is_relevant(Path::new("/home/u/.config"), config, dir));
    assert!(!is_relevant(Path::new("/home/u/.config/nvim"), config, dir));
}
