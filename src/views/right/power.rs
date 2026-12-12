//! Power button and the power menu model.

use iced::Element;

use crate::app::{App, Message};
use crate::services::power::Action;
use crate::surfaces::menu::{MenuEntry, MenuKind, MenuState};
use crate::theme::Theme;
use crate::widgets::icon::POWER;

/// Always-present power button; click opens the power menu.
pub fn button<'a>(theme: &Theme) -> Element<'a, Message> {
    super::icon_button(POWER, theme.palette.fg, theme, Message::OpenPowerMenu)
}

/// Menu entries; a confirm-required action shows `?` once armed.
pub fn menu(app: &App) -> MenuState {
    let entries = Action::ALL
        .iter()
        .map(|action| {
            let label = if armed(app, *action) {
                format!("{}?", action.label())
            } else {
                action.label().to_owned()
            };
            let entry = MenuEntry::row(label, Some(Message::PowerAction(*action)));
            if matches!(action, Action::Reboot | Action::Shutdown) {
                entry.danger()
            } else {
                entry
            }
        })
        .collect();

    MenuState {
        open: true,
        kind: MenuKind::Power,
        header: None,
        icon: None,
        entries,
        slider: None,
    }
}

fn armed(app: &App, action: Action) -> bool {
    app.pending_confirm
        .is_some_and(|(pending, _)| pending == action)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use std::time::Instant;

    #[test]
    fn menu_lists_every_action_and_marks_destructive_ones() {
        let app = App::new(Config::default());
        let menu = menu(&app);
        assert_eq!(menu.entries.len(), Action::ALL.len());
        assert_eq!(menu.entries[0].label, "Lock");
        assert!(!menu.entries[0].danger);
        assert!(menu.entries[3].danger);
        assert!(menu.entries[4].danger);
        assert!(menu.entries.iter().all(|entry| entry.enabled));
    }

    #[test]
    fn armed_action_gets_a_question_mark() {
        let mut app = App::new(Config::default());
        app.pending_confirm = Some((Action::Reboot, Instant::now()));
        let menu = menu(&app);
        assert_eq!(menu.entries[3].label, "Reboot?");
        assert_eq!(menu.entries[4].label, "Shut down");
    }
}
