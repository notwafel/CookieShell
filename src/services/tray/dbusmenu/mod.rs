//! `com.canonical.dbusmenu`: layout flattening and the calls the menu makes.

use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::Duration;

use tokio::sync::Mutex;
use zbus::Proxy;
use zbus::zvariant::{OwnedValue, Value};

pub const INTERFACE: &str = "com.canonical.dbusmenu";
/// A single menu call slower than this counts as a dead menu.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(2);
const MENU: i32 = 0;
const CLICKED: &str = "clicked";
/// Deepest submenu level rendered; deeper nodes are dropped.
const MAX_DEPTH: u8 = 8;

static CONNECTION: OnceLock<Mutex<Option<zbus::Connection>>> = OnceLock::new();

/// One rendered row of a tray menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuRow {
    pub id: i32,
    pub label: String,
    pub enabled: bool,
    pub separator: bool,
    /// Nesting level; submenu children are indented one step deeper.
    pub depth: u8,
}

/// One `GetLayout` node: id plus its `a{sv}` properties.
pub type Node = (i32, HashMap<String, OwnedValue>);
/// Wire form of a child node: id, properties and its own children.
type RawNode = (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>);

/// Why a menu call did not complete.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("DBusMenu: {0}")]
    Bus(#[from] zbus::Error),
    #[error("DBusMenu reply: {0}")]
    Decode(#[from] zbus::zvariant::Error),
    #[error("DBusMenu call timed out")]
    Timeout,
}

/// Flatten a layout tree into renderable rows.
///
/// Separators survive, hidden rows are dropped, disabled rows stay disabled and
/// submenu children are emitted one depth deeper under an inert group label.
pub fn flatten(nodes: &[Node]) -> Vec<MenuRow> {
    let mut rows = Vec::new();
    flatten_into(nodes, 0, &mut rows);
    rows
}

fn flatten_into(nodes: &[Node], depth: u8, rows: &mut Vec<MenuRow>) {
    if depth > MAX_DEPTH {
        return;
    }
    for (id, props) in nodes {
        if !flag(props, "visible", true) {
            continue;
        }
        if string(props, "type").as_deref() == Some("separator") {
            rows.push(MenuRow {
                id: *id,
                label: String::new(),
                enabled: false,
                separator: true,
                depth,
            });
            continue;
        }
        let children = children(props);
        let label = strip_mnemonic(&string(props, "label").unwrap_or_default());
        if label.is_empty() && children.is_empty() {
            continue;
        }
        let submenu = string(props, "children-display").as_deref() == Some("submenu");
        if submenu {
            if !label.is_empty() {
                rows.push(MenuRow {
                    id: *id,
                    label,
                    enabled: false,
                    separator: false,
                    depth,
                });
            }
        } else if !label.is_empty() {
            rows.push(MenuRow {
                id: *id,
                label,
                enabled: flag(props, "enabled", true),
                separator: false,
                depth,
            });
        }
        if !children.is_empty() {
            flatten_into(&children, depth.saturating_add(1), rows);
        }
    }
}

/// Drop mnemonic underscores; `__` is a literal underscore.
pub fn strip_mnemonic(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    let mut chars = label.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '_' {
            if chars.peek() == Some(&'_') {
                chars.next();
                out.push('_');
            }
        } else {
            out.push(character);
        }
    }
    out
}

fn children(props: &HashMap<String, OwnedValue>) -> Vec<Node> {
    let Some(value) = props.get("children") else {
        return Vec::new();
    };
    Vec::<OwnedValue>::try_from(value.clone())
        .map(|entries| {
            entries
                .into_iter()
                .filter_map(|entry| {
                    let (id, mut props, children) = RawNode::try_from(entry).ok()?;
                    if !children.is_empty() {
                        props.insert(
                            "children".to_owned(),
                            OwnedValue::try_from(Value::Array(children.into())).ok()?,
                        );
                    }
                    Some((id, props))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn string(props: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    String::try_from(props.get(key)?.clone()).ok()
}

fn flag(props: &HashMap<String, OwnedValue>, key: &str, fallback: bool) -> bool {
    props
        .get(key)
        .and_then(|value| bool::try_from(value.clone()).ok())
        .unwrap_or(fallback)
}

/// The tray's cached session connection; one per process, reset when it dies.
pub async fn connection() -> Result<zbus::Connection, Error> {
    let cell = CONNECTION.get_or_init(|| Mutex::new(None));
    let mut guard = cell.lock().await;
    if let Some(conn) = guard.as_ref() {
        return Ok(conn.clone());
    }
    let conn = zbus::Connection::session().await?;
    *guard = Some(conn.clone());
    Ok(conn)
}

async fn reset_connection() {
    let cell = CONNECTION.get_or_init(|| Mutex::new(None));
    *cell.lock().await = None;
}

/// Fetch and flatten the layout after `AboutToShow`.
pub async fn load(
    conn: &zbus::Connection,
    service: &str,
    path: &str,
) -> Result<Vec<MenuRow>, Error> {
    about_to_show(conn, service, path).await?;
    layout(conn, service, path).await
}

/// Ask the item to refresh its menu before the layout is read.
pub async fn about_to_show(
    conn: &zbus::Connection,
    service: &str,
    path: &str,
) -> Result<(), Error> {
    call(conn, service, path, "AboutToShow", &(MENU,))
        .await
        .map(|_| ())
}

/// Read the menu layout, revision `0`, every property.
pub async fn layout(
    conn: &zbus::Connection,
    service: &str,
    path: &str,
) -> Result<Vec<MenuRow>, Error> {
    let properties: &[&str] = &["label", "enabled", "visible", "type", "children-display"];
    let reply = call(conn, service, path, "GetLayout", &(MENU, -1i32, properties)).await?;
    let (_revision, (id, mut props, child_values)) = reply
        .body()
        .deserialize::<(u32, (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>))>()?;
    let child_count = child_values.len();
    if !child_values.is_empty() {
        props.insert(
            "children".to_owned(),
            OwnedValue::try_from(Value::Array(child_values.into()))?,
        );
    }
    // The layout root is a container, not a row: flatten its children so real
    // top-level rows start at depth 0.
    let has_label = props
        .get("label")
        .and_then(|value| String::try_from(value.clone()).ok())
        .is_some_and(|label| !label.is_empty());
    let nodes = if child_count > 0 && !has_label {
        children(&props)
    } else {
        vec![(id, props)]
    };
    Ok(flatten(&nodes))
}

/// Send a click for one row.
pub async fn event(
    conn: &zbus::Connection,
    service: &str,
    path: &str,
    id: i32,
) -> Result<(), Error> {
    call(
        conn,
        service,
        path,
        "Event",
        &(id, CLICKED, OwnedValue::from(0i32), 0u32),
    )
    .await
    .map(|_| ())
}

async fn call(
    conn: &zbus::Connection,
    service: &str,
    path: &str,
    method: &str,
    body: &(impl serde::Serialize + zbus::zvariant::DynamicType),
) -> Result<zbus::Message, Error> {
    let proxy = Proxy::new(conn, service, path, INTERFACE).await?;
    match tokio::time::timeout(CALL_TIMEOUT, proxy.call_method(method, body)).await {
        Ok(Ok(reply)) => Ok(reply),
        Ok(Err(error)) => {
            if matches!(error, zbus::Error::InputOutput(_)) {
                reset_connection().await;
            }
            Err(error.into())
        }
        Err(_) => Err(Error::Timeout),
    }
}

#[cfg(test)]
mod tests;
