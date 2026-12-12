//! `com.canonical.dbusmenu`: layout flattening and the calls the menu makes.

use std::collections::HashMap;
use std::time::Duration;

use zbus::Proxy;
use zbus::zvariant::{OwnedValue, Value};

pub const INTERFACE: &str = "com.canonical.dbusmenu";
/// A single menu call slower than this counts as a dead menu.
pub const CALL_TIMEOUT: Duration = Duration::from_secs(2);
const MENU: i32 = 0;
const CLICKED: &str = "clicked";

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
        if submenu && !children.is_empty() {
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

/// Fetch and flatten the layout after `AboutToShow`.
pub async fn load(service: &str, path: &str) -> Result<Vec<MenuRow>, Error> {
    about_to_show(service, path).await?;
    layout(service, path).await
}

/// Ask the item to refresh its menu before the layout is read.
pub async fn about_to_show(service: &str, path: &str) -> Result<(), Error> {
    call(service, path, "AboutToShow", &(MENU,))
        .await
        .map(|_| ())
}

/// Read the menu layout, revision `0`, every property.
pub async fn layout(service: &str, path: &str) -> Result<Vec<MenuRow>, Error> {
    let properties: &[&str] = &["label", "enabled", "visible", "type", "children-display"];
    let reply = call(service, path, "GetLayout", &(MENU, -1i32, properties)).await?;
    let (_revision, (id, mut props, children)) = reply
        .body()
        .deserialize::<(u32, (i32, HashMap<String, OwnedValue>, Vec<OwnedValue>))>()?;
    if !children.is_empty() {
        props.insert(
            "children".to_owned(),
            OwnedValue::try_from(Value::Array(children.into()))?,
        );
    }
    Ok(flatten(&[(id, props)]))
}

/// Send a click for one row.
pub async fn event(service: &str, path: &str, id: i32) -> Result<(), Error> {
    call(
        service,
        path,
        "Event",
        &(id, CLICKED, OwnedValue::from(0i32), 0u32),
    )
    .await
    .map(|_| ())
}

async fn call(
    service: &str,
    path: &str,
    method: &str,
    body: &(impl serde::Serialize + zbus::zvariant::DynamicType),
) -> Result<zbus::Message, Error> {
    let conn = zbus::Connection::session().await?;
    let proxy = Proxy::new(&conn, service, path, INTERFACE).await?;
    match tokio::time::timeout(CALL_TIMEOUT, proxy.call_method(method, body)).await {
        Ok(reply) => Ok(reply?),
        Err(_) => Err(Error::Timeout),
    }
}

#[cfg(test)]
mod tests;
