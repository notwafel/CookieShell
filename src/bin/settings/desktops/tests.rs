//! Desktop list edits, validation and the `[desktops]` round-trip.

use cookieshell::config::{Config, DesktopItem};

use super::*;

fn item(name: &str) -> DesktopItem {
    DesktopItem {
        name: name.to_owned(),
        label: name.to_owned(),
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    }
}

fn draft(names: &[&str]) -> Vec<Row> {
    let items: Vec<DesktopItem> = names.iter().map(|name| item(name)).collect();
    rows(&items)
}

#[test]
fn add_appends_a_valid_unique_desktop() {
    let mut rows = draft(&["main"]);
    assert!(add(&mut rows));
    assert_eq!(rows.len(), 2);
    let items = commit(&rows).expect("valid list");
    assert_ne!(items[0].name, items[1].name);
    assert_eq!(items[1].zoom, 1.0);
}

#[test]
fn add_stops_at_eight() {
    let names: Vec<String> = (0..MAX_DESKTOPS).map(|i| format!("d{i}")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut rows = draft(&refs);
    assert!(!add(&mut rows));
    assert_eq!(rows.len(), MAX_DESKTOPS);
}

#[test]
fn remove_drops_the_indexed_row() {
    let mut rows = draft(&["a", "b", "c"]);
    assert!(remove(&mut rows, 1));
    let items = commit(&rows).expect("valid list");
    assert_eq!(
        items
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "c"]
    );
}

#[test]
fn remove_refuses_the_last_desktop() {
    let mut rows = draft(&["main"]);
    assert!(!remove(&mut rows, 0));
    assert_eq!(rows.len(), 1);
}

#[test]
fn remove_refuses_an_out_of_range_index() {
    let mut rows = draft(&["a", "b"]);
    assert!(!remove(&mut rows, 2));
    assert_eq!(rows.len(), 2);
}

#[test]
fn commit_trims_a_padded_name() {
    let mut rows = draft(&["main"]);
    assert!(rename(&mut rows, 0, "  main  ".to_owned()));
    let items = commit(&rows).expect("valid list");
    assert_eq!(items[0].name, "main");
}

#[test]
fn an_empty_draft_cannot_commit() {
    let errors = commit(&[]).expect_err("empty draft");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].index, None);
}

#[test]
fn rename_replaces_the_name() {
    let mut rows = draft(&["main"]);
    assert!(rename(&mut rows, 0, "work".to_owned()));
    assert_eq!(rows[0].name, "work");
    assert!(!rename(&mut rows, 4, "lost".to_owned()));
}

#[test]
fn set_field_keeps_the_typed_text() {
    let mut rows = draft(&["main"]);
    assert!(set_field(&mut rows, 0, Field::X, "-".to_owned()));
    assert_eq!(rows[0].x, "-");
    assert!(!set_field(&mut rows, 3, Field::X, "1".to_owned()));
}

#[test]
fn an_empty_name_is_rejected() {
    let errors = validate(&[item("   ")]).expect_err("empty name");
    assert!(
        errors
            .iter()
            .any(|error| error.index == Some(0) && error.field == Field::Name)
    );
}

#[test]
fn a_duplicate_name_is_rejected_case_insensitively() {
    let errors = validate(&[item("Main"), item(" main ")]).expect_err("duplicate");
    assert!(
        errors
            .iter()
            .any(|error| error.index == Some(1) && error.field == Field::Name)
    );
}

#[test]
fn non_finite_numbers_are_rejected() {
    let mut bad = item("main");
    bad.x = f64::NAN;
    assert!(
        validate(&[bad.clone()])
            .expect_err("NaN x")
            .iter()
            .any(|error| error.field == Field::X)
    );

    bad = item("main");
    bad.y = f64::INFINITY;
    assert!(
        validate(&[bad])
            .expect_err("INF y")
            .iter()
            .any(|error| error.field == Field::Y)
    );

    let mut bad = item("main");
    bad.zoom = f64::NEG_INFINITY;
    assert!(
        validate(&[bad])
            .expect_err("INF zoom")
            .iter()
            .any(|error| error.field == Field::Zoom)
    );
}

#[test]
fn zoom_outside_the_range_is_rejected() {
    let mut bad = item("main");
    bad.zoom = 0.1;
    assert!(
        validate(&[bad])
            .expect_err("too small")
            .iter()
            .any(|error| error.field == Field::Zoom)
    );

    bad = item("main");
    bad.zoom = 3.5;
    assert!(
        validate(&[bad])
            .expect_err("too large")
            .iter()
            .any(|error| error.field == Field::Zoom)
    );
}

#[test]
fn an_empty_list_needs_at_least_one_desktop() {
    let errors = validate(&[]).expect_err("empty list");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].index, None);
}

#[test]
fn validate_rejects_more_than_eight_desktops() {
    let items: Vec<DesktopItem> = (0..MAX_DESKTOPS + 1)
        .map(|i| item(&format!("d{i}")))
        .collect();
    let errors = validate(&items).expect_err("too many");
    assert!(
        errors
            .iter()
            .any(|error| error.index.is_none() && error.message.contains("8"))
    );
}

#[test]
fn validation_returns_every_error_at_once() {
    let mut first = item("");
    first.x = f64::NAN;
    let mut second = item("main");
    second.zoom = 0.1;
    let errors = validate(&[first, second, item("main")]).expect_err("many errors");
    assert!(errors.len() >= 4, "got {errors:?}");
    assert!(errors.iter().any(|error| error.field == Field::Name));
    assert!(errors.iter().any(|error| error.field == Field::X));
    assert!(errors.iter().any(|error| error.field == Field::Zoom));
}

#[test]
fn unparseable_numbers_block_the_commit() {
    let mut rows = draft(&["main"]);
    set_field(&mut rows, 0, Field::X, "abc".to_owned());
    let errors = commit(&rows).expect_err("not a number");
    assert!(errors.iter().any(|error| error.index == Some(0)
        && error.field == Field::X
        && error.message == "Not a number"));
}

#[test]
fn reset_leaves_one_main_desktop() {
    let mut rows = draft(&["a", "b", "c"]);
    reset(&mut rows);
    let items = commit(&rows).expect("valid reset");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "main");
    assert_eq!((items[0].x, items[0].y, items[0].zoom), (0.0, 0.0, 1.0));
}

#[test]
fn desktops_round_trip_for_canvas_and_fixed() {
    for mode in ["canvas", "fixed"] {
        for count in [0usize, 1, MAX_DESKTOPS] {
            let mut config = Config::default();
            config.desktops.mode = mode.to_owned();
            config.desktops.snap_back = true;
            config.desktops.idle_ms = 1200;
            config.desktops.active_radius = 500.0;
            config.desktops.items = (0..count).map(|i| item(&format!("d{i}"))).collect();

            let text = toml::to_string_pretty(&config).expect("encode");
            let back: Config = toml::from_str(&text).expect("decode");
            assert_eq!(back.desktops, config.desktops, "{mode} with {count}");
        }
    }
}
