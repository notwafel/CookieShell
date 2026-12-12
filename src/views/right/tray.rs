//! Tray icons in the right zone and the menus they open.

use iced::widget::button as widget_button;
use iced::widget::button::Status;
use iced::widget::{Space, container, image, svg};
use iced::{Background, Border, Color, Element, Length};

use crate::app::Message;
use crate::services::tray::{Icon, TrayItem, dbusmenu::MenuRow};
use crate::surfaces::menu::{MenuEntry, MenuKind, MenuState};
use crate::theme::Theme;
use crate::widgets::icon::TRAY_CHEVRON;

/// One bar icon: which item it belongs to plus the decoded image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayIcon {
    pub service: String,
    pub icon: Option<Icon>,
}

impl TrayIcon {
    pub fn from_item(item: &TrayItem) -> Self {
        Self {
            service: item.service.clone(),
            icon: item.icon.clone(),
        }
    }
}

/// Split items into those that fit the bar and the overflow.
pub fn visible(items: &[TrayItem], max: usize) -> (&[TrayItem], &[TrayItem]) {
    items.split_at(max.min(items.len()))
}

/// One tray icon button; click opens the item's menu.
pub fn button<'a>(icon: &TrayIcon, theme: &Theme) -> Element<'a, Message> {
    let size = super::icon_size(theme);
    let padding = ((theme.metrics.bar_height - size) / 2.0 - 1.0).max(2.0) as u16;
    let hover = Color {
        a: 0.10,
        ..theme.palette.fg
    };
    widget_button(icon_element(icon.icon.as_ref(), size, theme))
        .padding([padding, padding])
        .on_press(Message::OpenTrayMenu(icon.service.clone()))
        .style(move |_theme, status| widget_button::Style {
            background: matches!(status, Status::Hovered | Status::Pressed)
                .then_some(Background::Color(hover)),
            border: Border::default().rounded(6),
            ..widget_button::Style::default()
        })
        .into()
}

/// Chevron for the items that did not fit the bar.
pub fn chevron<'a>(theme: &Theme) -> Element<'a, Message> {
    super::icon_button(TRAY_CHEVRON, theme.palette.fg, theme, Message::OpenTrayList)
}

/// One item's DBusMenu rows, flattened into the shared menu surface.
pub fn item_menu(item: &TrayItem, path: &str, rows: &[MenuRow]) -> MenuState {
    let entries = rows
        .iter()
        .map(|row| {
            if row.separator {
                return MenuEntry::separator();
            }
            let on_press = row.enabled.then(|| Message::TrayMenuClick {
                service: item.service.clone(),
                path: path.to_owned(),
                id: row.id,
            });
            let mut entry = MenuEntry::row(row.label.clone(), on_press);
            entry.indent = row.depth;
            entry
        })
        .collect();

    MenuState {
        open: true,
        kind: MenuKind::Tray,
        header: Some((item.title.clone(), item.status.clone())),
        icon: item.icon.clone(),
        entries,
        slider: None,
    }
}

/// The overflow list: every item past the bar limit.
pub fn list_menu(items: &[TrayItem]) -> MenuState {
    let entries = items
        .iter()
        .map(|item| {
            MenuEntry::row(
                label(item),
                Some(Message::OpenTrayMenu(item.service.clone())),
            )
        })
        .collect();
    MenuState {
        open: true,
        kind: MenuKind::TrayList,
        header: Some(("Tray".to_owned(), format!("{} items", items.len()))),
        icon: None,
        entries,
        slider: None,
    }
}

/// Title for the overflow list, falling back to the service name.
pub fn label(item: &TrayItem) -> String {
    if item.title.is_empty() {
        item.service.clone()
    } else {
        item.title.clone()
    }
}

fn icon_element<'a>(icon: Option<&Icon>, size: f32, theme: &Theme) -> Element<'a, Message> {
    match icon {
        Some(Icon::Image(handle)) => image(handle.clone()).width(size).height(size).into(),
        Some(Icon::Svg(handle)) => svg(handle.clone()).width(size).height(size).into(),
        None => {
            let color = theme.palette.muted;
            container(Space::new())
                .width(Length::Fixed(size * 0.6))
                .height(Length::Fixed(size * 0.6))
                .style(move |_| container::Style {
                    background: Some(Background::Color(color)),
                    border: Border::default().rounded(999),
                    ..container::Style::default()
                })
                .into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(service: &str, title: &str) -> TrayItem {
        TrayItem {
            service: service.to_owned(),
            path: crate::services::tray::ITEM_PATH.to_owned(),
            title: title.to_owned(),
            status: "Active".to_owned(),
            icon: None,
            menu_path: None,
        }
    }

    #[test]
    fn overflow_starts_after_the_limit() {
        let items = vec![item("a", "A"), item("b", "B"), item("c", "C")];
        let (shown, rest) = visible(&items, 2);
        assert_eq!(shown.len(), 2);
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].service, "c");
    }

    #[test]
    fn a_large_limit_shows_everything() {
        let items = vec![item("a", "A")];
        let (shown, rest) = visible(&items, 8);
        assert_eq!(shown.len(), 1);
        assert!(rest.is_empty());
    }

    #[test]
    fn item_menu_indents_children_and_keeps_ids() {
        let item = item("svc", "Network");
        let rows = vec![
            MenuRow {
                id: 1,
                label: "Network".to_owned(),
                enabled: false,
                separator: false,
                depth: 0,
            },
            MenuRow {
                id: 2,
                label: "Enable".to_owned(),
                enabled: true,
                separator: false,
                depth: 1,
            },
        ];
        let menu = item_menu(&item, &item.path, &rows);
        assert_eq!(menu.kind, MenuKind::Tray);
        assert_eq!(
            menu.header,
            Some(("Network".to_owned(), "Active".to_owned()))
        );
        assert_eq!(menu.entries.len(), 2);
        assert!(!menu.entries[0].enabled);
        assert_eq!(menu.entries[1].indent, 1);
        assert!(matches!(
            menu.entries[1].on_press,
            Some(Message::TrayMenuClick { id: 2, .. })
        ));
        assert!(menu.entries.iter().all(|entry| !entry.danger));
    }

    #[test]
    fn list_menu_opens_each_item_menu() {
        let menu = list_menu(&[item("svc", ""), item("other", "Other")]);
        assert_eq!(menu.kind, MenuKind::TrayList);
        assert_eq!(menu.entries[0].label, "svc");
        assert_eq!(menu.entries[1].label, "Other");
        assert!(matches!(
            menu.entries[0].on_press,
            Some(Message::OpenTrayMenu(ref service)) if service == "svc"
        ));
    }

    #[test]
    fn iconless_items_and_chevron_build() {
        let theme = Theme::from_config(&crate::config::Config::default());
        let _ = button(&TrayIcon::from_item(&item("svc", "Tray")), &theme);
        let _ = chevron(&theme);
    }
}
