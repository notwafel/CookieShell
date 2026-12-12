//! Power menu actions and the two-click confirmation window.

use std::time::Instant;

use iced::Task;

use crate::app::{App, Message};
use crate::services::power::{self, Confirm};
use crate::surfaces::menu::MenuKind;
use crate::views::right::power as power_view;

/// One power entry click; the second click inside the window runs it.
pub fn power(app: &mut App, action: power::Action) -> Task<Message> {
    let (decision, pending) = power::confirm_action(
        app.pending_confirm,
        action,
        Instant::now(),
        &app.cfg.modules.power.confirm,
    );
    app.pending_confirm = pending;

    match decision {
        Confirm::Run => {
            if let Err(error) = action.run() {
                tracing::warn!(%error, ?action, "power action failed");
            }
            super::panel::panel_dismiss(app)
        }
        Confirm::Arm => {
            if app.menu.open && app.menu.kind == MenuKind::Power {
                app.menu = power_view::menu(app);
            }
            Task::none()
        }
    }
}

/// Drop an armed confirmation that outlived the window; `true` when it did.
pub fn expire_confirm(app: &mut App) -> bool {
    if !power::expired(app.pending_confirm, Instant::now()) {
        return false;
    }
    app.pending_confirm = None;
    if app.menu.open && app.menu.kind == MenuKind::Power {
        app.menu = power_view::menu(app);
    }
    true
}
