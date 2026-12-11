//! Power actions and the two-click confirmation window.

use std::io;
use std::time::{Duration, Instant};

use crate::util::spawn;

/// How long an armed action waits for its second click.
pub const CONFIRM_WINDOW: Duration = Duration::from_secs(3);

/// One entry of the power menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Lock,
    Logout,
    Suspend,
    Reboot,
    Shutdown,
}

impl Action {
    /// Menu order.
    pub const ALL: [Action; 5] = [
        Action::Lock,
        Action::Logout,
        Action::Suspend,
        Action::Reboot,
        Action::Shutdown,
    ];

    /// Config name used by `modules.power.confirm`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Lock => "lock",
            Self::Logout => "logout",
            Self::Suspend => "suspend",
            Self::Reboot => "reboot",
            Self::Shutdown => "shutdown",
        }
    }

    /// Menu label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Lock => "Lock",
            Self::Logout => "Log out",
            Self::Suspend => "Suspend",
            Self::Reboot => "Reboot",
            Self::Shutdown => "Shut down",
        }
    }

    /// Run the action detached; no terminal is needed.
    pub fn run(self) -> io::Result<()> {
        match self {
            Self::Lock => spawn::spawn_detached("loginctl", &["lock-session"]),
            Self::Logout => match std::env::var("XDG_SESSION_ID") {
                Ok(id) if !id.is_empty() => {
                    spawn::spawn_detached("loginctl", &["terminate-session", &id])
                }
                _ => Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "XDG_SESSION_ID is not set",
                )),
            },
            Self::Suspend => spawn::spawn_detached("systemctl", &["suspend"]),
            Self::Reboot => spawn::spawn_detached("systemctl", &["reboot"]),
            Self::Shutdown => spawn::spawn_detached("systemctl", &["poweroff"]),
        }
    }
}

/// Whether `action` is listed in `modules.power.confirm`.
pub fn needs_confirm(action: Action, confirm: &[String]) -> bool {
    confirm
        .iter()
        .any(|name| name.eq_ignore_ascii_case(action.name()))
}

/// What a click on a power entry should do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirm {
    /// Run the action now.
    Run,
    /// Show the confirmation label and wait for a second click.
    Arm,
}

/// Advance the two-click state machine.
///
/// Returns the decision and the new pending action. A confirm-required action
/// runs only when it was armed less than [`CONFIRM_WINDOW`] ago.
pub fn confirm_action(
    pending: Option<(Action, Instant)>,
    action: Action,
    now: Instant,
    confirm: &[String],
) -> (Confirm, Option<(Action, Instant)>) {
    if !needs_confirm(action, confirm) {
        return (Confirm::Run, None);
    }
    match pending {
        Some((armed, at))
            if armed == action && now.saturating_duration_since(at) <= CONFIRM_WINDOW =>
        {
            (Confirm::Run, None)
        }
        _ => (Confirm::Arm, Some((action, now))),
    }
}

/// Whether an armed confirmation has waited longer than the window.
pub fn expired(pending: Option<(Action, Instant)>, now: Instant) -> bool {
    pending.is_some_and(|(_, at)| now.saturating_duration_since(at) >= CONFIRM_WINDOW)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn power_confirmation_only_for_configured_actions() {
        let confirm = vec!["reboot".to_string(), "shutdown".to_string()];
        assert!(needs_confirm(Action::Reboot, &confirm));
        assert!(needs_confirm(Action::Shutdown, &confirm));
        assert!(!needs_confirm(Action::Lock, &confirm));
        assert!(!needs_confirm(Action::Suspend, &confirm));
    }

    #[test]
    fn confirmation_names_ignore_case() {
        let confirm = vec!["Reboot".to_string()];
        assert!(needs_confirm(Action::Reboot, &confirm));
    }

    #[test]
    fn confirm_window_arms_then_runs() {
        let confirm = vec!["reboot".to_string()];
        let t0 = Instant::now();

        let (decision, pending) = confirm_action(None, Action::Reboot, t0, &confirm);
        assert_eq!(decision, Confirm::Arm);
        assert_eq!(pending.map(|(action, _)| action), Some(Action::Reboot));

        let (decision, pending) = confirm_action(
            pending,
            Action::Reboot,
            t0 + Duration::from_secs(2),
            &confirm,
        );
        assert_eq!(decision, Confirm::Run);
        assert!(pending.is_none());
    }

    #[test]
    fn confirm_window_expires() {
        let confirm = vec!["reboot".to_string()];
        let t0 = Instant::now();
        let (decision, pending) = confirm_action(
            Some((Action::Reboot, t0)),
            Action::Reboot,
            t0 + Duration::from_secs(4),
            &confirm,
        );
        assert_eq!(decision, Confirm::Arm);
        assert_eq!(pending.map(|(_, at)| at), Some(t0 + Duration::from_secs(4)));
    }

    #[test]
    fn a_different_action_rearms() {
        let confirm = vec!["reboot".to_string(), "shutdown".to_string()];
        let t0 = Instant::now();
        let (decision, pending) = confirm_action(
            Some((Action::Reboot, t0)),
            Action::Shutdown,
            t0 + Duration::from_secs(1),
            &confirm,
        );
        assert_eq!(decision, Confirm::Arm);
        assert_eq!(pending.map(|(action, _)| action), Some(Action::Shutdown));
    }

    #[test]
    fn actions_without_confirmation_run_immediately() {
        let confirm = vec!["reboot".to_string()];
        let (decision, pending) = confirm_action(
            Some((Action::Reboot, Instant::now())),
            Action::Lock,
            Instant::now(),
            &confirm,
        );
        assert_eq!(decision, Confirm::Run);
        assert!(pending.is_none());
    }

    #[test]
    fn pending_confirm_expires_after_the_window() {
        let t0 = Instant::now();
        let pending = Some((Action::Reboot, t0));
        assert!(!expired(pending, t0 + Duration::from_secs(2)));
        assert!(expired(pending, t0 + Duration::from_secs(3)));
        assert!(!expired(None, t0));
    }
}
