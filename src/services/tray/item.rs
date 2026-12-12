//! Reading one Status Notifier item's properties.

use zbus::Connection;
use zbus::zvariant::OwnedObjectPath;

use super::icon::{self, IconCache};
use super::{ITEM_INTERFACE, TrayItem};

/// Read one item's title, status, menu and icon.
pub(super) async fn read_item(
    conn: &Connection,
    service: &str,
    path: &str,
    cache: &mut IconCache,
) -> Option<TrayItem> {
    let proxy = zbus::Proxy::new_owned(
        conn.clone(),
        service.to_owned(),
        path.to_owned(),
        ITEM_INTERFACE,
    )
    .await
    .ok()?;
    let title = proxy.get_property::<String>("Title").await;
    let status = proxy.get_property::<String>("Status").await;
    // A missing property is not fatal; only an object that answers nothing is.
    let (title, status) = match (title, status) {
        (Ok(title), Ok(status)) => (title, status),
        (Ok(title), Err(_)) => (title, String::new()),
        (Err(_), Ok(status)) => (String::new(), status),
        (Err(_), Err(_)) => return None,
    };
    let menu = proxy
        .get_property::<OwnedObjectPath>("Menu")
        .await
        .ok()
        .filter(|path| path.as_str() != "/");
    let pixmaps = proxy
        .get_property::<Vec<(i32, i32, Vec<u8>)>>("IconPixmap")
        .await
        .unwrap_or_default();
    let icon = match icon::pixmap_icon(&pixmaps) {
        Some(icon) => Some(icon),
        None => {
            let name = proxy
                .get_property::<String>("IconName")
                .await
                .unwrap_or_default();
            cache.get(service, &name)
        }
    };
    Some(TrayItem {
        service: service.to_owned(),
        path: path.to_owned(),
        title,
        status,
        icon,
        menu_path: menu,
    })
}
