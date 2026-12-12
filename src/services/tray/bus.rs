//! Bus probes and the shared item-signal stream.

use zbus::Connection;

use super::ITEM_INTERFACE;

/// Signals that mean an item's rendered state changed; every item interface
/// uses the same names, so one rule covers all items.
pub(super) async fn item_signals(conn: &Connection) -> zbus::Result<zbus::MessageStream> {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(ITEM_INTERFACE)?
        .build();
    zbus::MessageStream::for_match_rule(rule, conn, Some(64)).await
}

/// Probe the bus before deciding that the item list, not the connection, is
/// empty.
pub(super) async fn bus_alive(conn: &Connection) -> bool {
    match zbus::Proxy::new(
        conn,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )
    .await
    {
        Ok(proxy) => proxy.call_method("GetId", &()).await.is_ok(),
        Err(_) => false,
    }
}

/// Does `service` still own a bus name? Used to tell a transient read failure
/// from an item that really went away.
pub(super) async fn service_has_owner(conn: &Connection, service: &str) -> bool {
    let Ok(name) = zbus::names::BusName::try_from(service.to_owned()) else {
        return false;
    };
    match zbus::fdo::DBusProxy::new(conn).await {
        Ok(proxy) => proxy.name_has_owner(name).await.unwrap_or(false),
        Err(_) => false,
    }
}
