//! Tray state, icon menus and overflow list.

use iced::Task;

use crate::app::{App, Message, surfaces};
use crate::services::ServiceState;
use crate::services::tray::{self, TrayState, dbusmenu};
use crate::surfaces::menu::MenuKind;
use crate::views::right::tray as view;

/// Store the latest tray state; a vanished item closes its open menu.
pub fn state(app: &mut App, state: ServiceState<TrayState>) -> Task<Message> {
    app.tray = state;
    if let Some((service, _)) = app.tray_menu.clone() {
        if item(app, &service).is_none() {
            return super::panel::panel_dismiss(app);
        }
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

/// A layout arrived for a click; open the menu surface.
pub fn opened(
    app: &mut App,
    service: String,
    path: String,
    rows: Result<Vec<dbusmenu::MenuRow>, String>,
) -> Task<Message> {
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
            if let Err(error) = dbusmenu::event(&service, &path, id).await {
                tracing::warn!(%error, "tray menu event failed");
            }
            let rows = dbusmenu::load(&service, &path)
                .await
                .map_err(|error| error.to_string());
            Message::TrayMenuRefresh {
                service,
                path,
                rows,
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
            let rows = dbusmenu::load(&service, &path)
                .await
                .map_err(|error| error.to_string());
            Message::TrayMenuOpened {
                service,
                path,
                rows,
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
