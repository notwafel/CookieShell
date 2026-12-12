//! Desktop list edits and validation for the Infinity Desktop page.

use cookieshell::config::DesktopItem;

/// Most desktops the editor and the shell support.
pub const MAX_DESKTOPS: usize = 8;
/// Smallest accepted zoom.
pub const ZOOM_MIN: f64 = 0.2;
/// Largest accepted zoom.
pub const ZOOM_MAX: f64 = 3.0;

const EMPTY: &str = "Add at least one desktop";
const TOO_MANY: &str = "At most 8 desktops";
const NAME_EMPTY: &str = "Name is required";
const NAME_DUPLICATE: &str = "Name is already used";
const NOT_A_NUMBER: &str = "Not a number";
const NOT_FINITE: &str = "Must be a finite number";
const ZOOM_RANGE: &str = "Zoom must be between 0.2 and 3.0";

/// One editable field of a desktop row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Name,
    Label,
    X,
    Y,
    Zoom,
}

/// One validation problem; `index` is the row, `None` for the whole list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    pub index: Option<usize>,
    pub field: Field,
    pub message: &'static str,
}

/// One row as typed; numeric fields stay text so partial input is not lost.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub name: String,
    pub label: String,
    pub x: String,
    pub y: String,
    pub zoom: String,
}

impl Row {
    fn from_item(item: &DesktopItem) -> Self {
        Self {
            name: item.name.clone(),
            label: item.label.clone(),
            x: item.x.to_string(),
            y: item.y.to_string(),
            zoom: item.zoom.to_string(),
        }
    }
}

/// Editable rows for a configured list.
pub fn rows(items: &[DesktopItem]) -> Vec<Row> {
    items.iter().map(Row::from_item).collect()
}

/// Append a desktop; refused at the maximum. The name is unique as typed.
pub fn add(rows: &mut Vec<Row>) -> bool {
    if rows.len() >= MAX_DESKTOPS {
        return false;
    }
    let mut number = rows.len() + 1;
    while rows.iter().any(|row| {
        row.name
            .trim()
            .eq_ignore_ascii_case(&format!("desktop-{number}"))
    }) {
        number += 1;
    }
    rows.push(Row {
        name: format!("desktop-{number}"),
        label: format!("Desktop {number}"),
        x: "0".to_owned(),
        y: "0".to_owned(),
        zoom: "1".to_owned(),
    });
    true
}

/// Remove one desktop; the last one is kept.
pub fn remove(rows: &mut Vec<Row>, index: usize) -> bool {
    if rows.len() <= 1 || index >= rows.len() {
        return false;
    }
    rows.remove(index);
    true
}

/// Replace one desktop name.
pub fn rename(rows: &mut [Row], index: usize, name: String) -> bool {
    let Some(row) = rows.get_mut(index) else {
        return false;
    };
    row.name = name;
    true
}

/// Replace one field with the exact text typed.
pub fn set_field(rows: &mut [Row], index: usize, field: Field, value: String) -> bool {
    let Some(row) = rows.get_mut(index) else {
        return false;
    };
    match field {
        Field::Name => row.name = value,
        Field::Label => row.label = value,
        Field::X => row.x = value,
        Field::Y => row.y = value,
        Field::Zoom => row.zoom = value,
    }
    true
}

/// One `main` desktop at the canvas origin.
pub fn reset(rows: &mut Vec<Row>) {
    *rows = vec![Row {
        name: "main".to_owned(),
        label: "Main".to_owned(),
        x: "0".to_owned(),
        y: "0".to_owned(),
        zoom: "1".to_owned(),
    }];
}

/// Parse every row and validate the result; all problems are returned at once.
pub fn commit(rows: &[Row]) -> Result<Vec<DesktopItem>, Vec<FieldError>> {
    let mut errors = Vec::new();
    let mut items = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        items.push(DesktopItem {
            name: row.name.trim().to_owned(),
            label: row.label.clone(),
            x: number(&row.x, index, Field::X, 0.0, &mut errors),
            y: number(&row.y, index, Field::Y, 0.0, &mut errors),
            zoom: number(&row.zoom, index, Field::Zoom, 1.0, &mut errors),
        });
    }
    if let Err(mut found) = validate(&items) {
        errors.append(&mut found);
    }
    if errors.is_empty() {
        Ok(items)
    } else {
        Err(errors)
    }
}

/// Every problem in a configured list: empty names, duplicates, non-finite
/// numbers, zoom outside `ZOOM_MIN..=ZOOM_MAX`, and an empty list.
pub fn validate(items: &[DesktopItem]) -> Result<(), Vec<FieldError>> {
    let mut errors = Vec::new();
    if items.is_empty() {
        errors.push(FieldError {
            index: None,
            field: Field::Name,
            message: EMPTY,
        });
    } else if items.len() > MAX_DESKTOPS {
        errors.push(FieldError {
            index: None,
            field: Field::Name,
            message: TOO_MANY,
        });
    }
    let mut seen: Vec<String> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let name = item.name.trim();
        if name.is_empty() {
            errors.push(FieldError {
                index: Some(index),
                field: Field::Name,
                message: NAME_EMPTY,
            });
        } else if seen.iter().any(|other| other.eq_ignore_ascii_case(name)) {
            errors.push(FieldError {
                index: Some(index),
                field: Field::Name,
                message: NAME_DUPLICATE,
            });
        } else {
            seen.push(name.to_owned());
        }
        finite(item.x, index, Field::X, &mut errors);
        finite(item.y, index, Field::Y, &mut errors);
        if finite(item.zoom, index, Field::Zoom, &mut errors)
            && !(ZOOM_MIN..=ZOOM_MAX).contains(&item.zoom)
        {
            errors.push(FieldError {
                index: Some(index),
                field: Field::Zoom,
                message: ZOOM_RANGE,
            });
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Parse one numeric field; a malformed value falls back and records an error.
fn number(
    text: &str,
    index: usize,
    field: Field,
    fallback: f64,
    errors: &mut Vec<FieldError>,
) -> f64 {
    match text.trim().parse::<f64>() {
        Ok(value) => value,
        Err(_) => {
            errors.push(FieldError {
                index: Some(index),
                field,
                message: NOT_A_NUMBER,
            });
            fallback
        }
    }
}

/// Record a non-finite value; true when it is finite.
fn finite(value: f64, index: usize, field: Field, errors: &mut Vec<FieldError>) -> bool {
    if value.is_finite() {
        return true;
    }
    errors.push(FieldError {
        index: Some(index),
        field,
        message: NOT_FINITE,
    });
    false
}

#[cfg(test)]
#[path = "desktops/tests.rs"]
mod tests;
