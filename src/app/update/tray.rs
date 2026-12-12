//! Tray state, icon menus and overflow list.

use iced::Task;

use crate::app::{App, Message, surfaces};
use crate::services::ServiceState;
use crate::services::tray::{self, TrayState, dbusmenu};
use crate::surfaces::menu::MenuKind;
use crate::views::right::tray as view;

/// Store the latest tray state; a vanished item closes its open menu and the
/// overflow list follows the current items.
pub fn state(app: &mut App, state: ServiceState<TrayState>) -> Task<Message> {
    app.tray = state;
    if let Some((service, _)) = app.tray_menu.clone() {
        if item(app, &service).is_none() {
            return super::panel::panel_dismiss(app);
        }
    }
    if app.menu.open && app.menu.kind == MenuKind::TrayList {
        let ServiceState::Ready(state) = &app.tray else {
            return super::panel::panel_dismiss(app);
        };
        let (_, rest) = view::visible(&state.items, app.cfg.modules.tray.max_items);
        if rest.is_empty() {
            return super::panel::panel_dismiss(app);
        }
        app.menu = view::list_menu(rest);
        return surfaces::resize_menu(app);
    }
    Task::none()
}

/// Tray icon click: fetch the item's layout and open the menu.
pub fn open(app: &mut App, service: String) -> Task<Message> {
    let Some(path) = item(app, &service)
        .and_then(|item| item.menu_path.as_ref())
        .map(|path| path.as_str().to_owned())
    else {
        return Task::none();
    };
    app.pending_tray_menu = Some((service.clone(), path.clone()));
    load(service, path)
}

/// Overflow chevron: list every item past the bar limit.
pub fn open_list(app: &mut App) -> Task<Message> {
    let ServiceState::Ready(state) = &app.tray else {
        return Task::none();
    };
    let (_, rest) = view::visible(&state.items, app.cfg.modules.tray.max_items);
    if rest.is_empty() {
        return Task::none();
    }
    let menu = view::list_menu(rest);
    super::panel::open_menu(app, menu)
}

/// A layout arrived for a click; open the menu only if that click is still the
/// pending one.
pub fn opened(
    app: &mut App,
    service: String,
    path: String,
    rows: Result<Vec<dbusmenu::MenuRow>, String>,
) -> Task<Message> {
    if app.pending_tray_menu.as_ref() != Some(&(service.clone(), path.clone())) {
        return Task::none();
    }
    app.pending_tray_menu = None;
    let rows = match rows {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(%error, %service, "cannot read the tray menu");
            return Task::none();
        }
    };
    let Some(item) = item(app, &service) else {
        return Task::none();
    };
    let menu = view::item_menu(item, &path, &rows);
    let task = super::panel::open_menu(app, menu);
    if app.menu.open {
        app.tray_menu = Some((service, path));
    }
    task
}

/// One row click: send the event, then re-read the layout.
pub fn click(_app: &mut App, service: String, path: String, id: i32) -> Task<Message> {
    Task::perform(
        async move {
            let rows = match dbusmenu::connection().await {
                Ok(conn) => {
                    if let Err(error) = dbusmenu::event(&conn, &service, &path, id).await {
                        tracing::warn!(%error, "tray menu event failed");
                    }
                    dbusmenu::load(&conn, &service, &path).await
                }
                Err(error) => Err(error),
            };
            Message::TrayMenuRefresh {
                service,
                path,
                rows: rows.map_err(|error| error.to_string()),
            }
        },
        |message| message,
    )
}

/// Layout re-read after a click; applied only while that menu is open.
pub fn refresh(
    app: &mut App,
    service: String,
    path: String,
    rows: Result<Vec<dbusmenu::MenuRow>, String>,
) -> Task<Message> {
    if !(app.menu.open && app.menu.kind == MenuKind::Tray) {
        return Task::none();
    }
    if app.tray_menu.as_ref() != Some(&(service.clone(), path.clone())) {
        return Task::none();
    }
    let rows = match rows {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(%error, %service, "cannot refresh the tray menu");
            return Task::none();
        }
    };
    let Some(item) = item(app, &service) else {
        return Task::none();
    };
    app.menu = view::item_menu(item, &path, &rows);
    surfaces::resize_menu(app)
}

fn load(service: String, path: String) -> Task<Message> {
    Task::perform(
        async move {
            let rows = match dbusmenu::connection().await {
                Ok(conn) => dbusmenu::load(&conn, &service, &path).await,
                Err(error) => Err(error),
            };
            Message::TrayMenuOpened {
                service,
                path,
                rows: rows.map_err(|error| error.to_string()),
            }
        },
        |message| message,
    )
}

fn item<'a>(app: &'a App, service: &str) -> Option<&'a tray::TrayItem> {
    match &app.tray {
        ServiceState::Ready(state) => state.items.iter().find(|item| item.service == service),
        ServiceState::Unavailable(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::services::tray::{ITEM_PATH, TrayItem, TrayMode};
    use zbus::zvariant::OwnedObjectPath;

    fn item(service: &str, menu: &str) -> TrayItem {
        TrayItem {
            service: service.to_owned(),
            path: ITEM_PATH.to_owned(),
            title: service.to_owned(),
            status: "Active".to_owned(),
            icon: None,
            menu_path: Some(OwnedObjectPath::try_from(menu).unwrap()),
        }
    }

    fn app_with(items: Vec<TrayItem>) -> App {
        let mut app = App::new(Config::default());
        app.tray = ServiceState::Ready(TrayState {
            mode: TrayMode::Auto,
            items,
            watcher_owner: None,
        });
        app
    }

    #[test]
    fn a_dismissed_layout_does_not_reopen_the_menu() {
        let mut app = app_with(vec![item("a", "/MenuA")]);
        let _ = open(&mut app, "a".to_owned());
        assert_eq!(
            app.pending_tray_menu,
            Some(("a".to_owned(), "/MenuA".to_owned()))
        );
        let _ = super::super::panel::panel_dismiss(&mut app);
        let _ = opened(
            &mut app,
            "a".to_owned(),
            "/MenuA".to_owned(),
            Ok(Vec::new()),
        );
        assert!(!app.menu.open);
        assert_eq!(app.pending_tray_menu, None);
    }

    #[test]
    fn a_late_layout_for_another_item_is_dropped() {
        let mut app = app_with(vec![item("a", "/MenuA"), item("b", "/MenuB")]);
        let _ = open(&mut app, "a".to_owned());
        let _ = open(&mut app, "b".to_owned());
        let _ = opened(
            &mut app,
            "a".to_owned(),
            "/MenuA".to_owned(),
            Ok(Vec::new()),
        );
        assert!(!app.menu.open);
        let _ = opened(
            &mut app,
            "b".to_owned(),
            "/MenuB".to_owned(),
            Ok(Vec::new()),
        );
        assert!(app.menu.open);
        assert_eq!(app.menu.kind, MenuKind::Tray);
        assert_eq!(app.tray_menu, Some(("b".to_owned(), "/MenuB".to_owned())));
    }

    #[test]
    fn the_overflow_list_follows_the_item_set() {
        let mut app = app_with(vec![
            item("a", "/MenuA"),
            item("b", "/MenuB"),
            item("c", "/MenuC"),
        ]);
        app.cfg.modules.tray.max_items = 1;
        let (_, rest) = view::visible(
            match &app.tray {
                ServiceState::Ready(state) => &state.items,
                ServiceState::Unavailable(_) => &[],
            },
            app.cfg.modules.tray.max_items,
        );
        app.menu = view::list_menu(rest);
        let _ = state(
            &mut app,
            ServiceState::Ready(TrayState {
                mode: TrayMode::Auto,
                items: vec![item("a", "/MenuA")],
                watcher_owner: None,
            }),
        );
        assert!(!app.menu.open, "an empty overflow closes the list");
    }
}
