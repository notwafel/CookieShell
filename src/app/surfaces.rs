//! Which window id belongs to which surface role, plus panel lifecycle.

use std::collections::HashMap;

use iced::Task;
use iced::window::Id;
use iced_exwlshell::reexport::{
    Anchor, BlurOption, KeyboardInteractivity, Layer, LayerSize, Margin, NewLayerShellSettings,
    OutputOption,
};

use super::{App, Message};

/// Namespace for the expanded panel surface.
pub const PANEL_NAMESPACE: &str = "cookieshell-panel";
/// Namespace for the click-catching scrim.
pub const SCRIM_NAMESPACE: &str = "cookieshell-scrim";

/// The four layer surfaces the shell owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Bar,
    Panel,
    Scrim,
    Menu,
}

/// Window ids by role; a role is absent while its surface is closed.
#[derive(Debug, Default)]
pub struct Registry {
    ids: HashMap<Role, Id>,
    reserved: HashMap<Id, Role>,
}

impl Registry {
    /// Allocate an id for a surface that has not appeared yet. A previous
    /// reservation for the same role is dropped: one role, one pending id.
    pub fn reserve(&mut self, role: Role) -> Id {
        self.reserved.retain(|_, pending| *pending != role);
        let id = Id::unique();
        self.reserved.insert(id, role);
        id
    }

    /// Drop a reservation for a surface that never appeared.
    pub fn cancel(&mut self, id: Id) {
        self.reserved.remove(&id);
    }

    pub fn role(&self, id: Id) -> Option<Role> {
        self.ids
            .iter()
            .find_map(|(role, window)| (*window == id).then_some(*role))
            .or_else(|| self.reserved.get(&id).copied())
    }

    pub fn get(&self, role: Role) -> Option<Id> {
        self.ids.get(&role).copied()
    }

    pub fn has_pending(&self, role: Role) -> bool {
        self.reserved.values().any(|pending| *pending == role)
    }

    pub fn set(&mut self, role: Role, id: Option<Id>) {
        match id {
            Some(id) => {
                self.reserved.remove(&id);
                self.ids.insert(role, id);
            }
            None => {
                self.ids.remove(&role);
                self.reserved.retain(|_, pending| *pending != role);
            }
        }
    }
}

/// Open the panel and its scrim; refuses while fullscreen or already open.
pub fn open_panel(app: &mut App) -> Task<Message> {
    if app.feed.fullscreen().is_some() {
        app.panel.close();
        return Task::none();
    }
    if app.registry.get(Role::Panel).is_some() || app.registry.has_pending(Role::Panel) {
        return Task::none();
    }
    spawn(app, Role::Scrim, scrim_settings(app)).chain(spawn(app, Role::Panel, panel_settings(app)))
}

/// Close the panel first, then the scrim.
pub fn close_panel(app: &mut App) -> Task<Message> {
    despawn(app, Role::Panel).chain(despawn(app, Role::Scrim))
}

/// Resize the mapped panel to the current tab height.
///
/// shortcut: a tab change before the surface's first `ShellAppeared` is
/// skipped; the pending surface keeps the height it was created with.
pub fn resize_panel(app: &mut App) -> Task<Message> {
    let Some(id) = app.registry.get(Role::Panel) else {
        return Task::none();
    };
    Task::done(Message::LayoutChange {
        id,
        anchor: Anchor::Top,
        size: panel_size(app),
    })
}

/// Surface size for the current tab and lyrics mode.
pub fn panel_size(app: &App) -> LayerSize {
    LayerSize::px(
        app.cfg.island.width_expanded.max(1),
        u32::from(app.panel.height()).max(1),
    )
}

/// Output for every surface: the bar's configured output.
pub fn output_option(output: &str) -> OutputOption {
    match output {
        "" | "auto" => OutputOption::Active,
        name => OutputOption::OutputName(name.to_owned()),
    }
}

fn spawn(app: &mut App, role: Role, settings: NewLayerShellSettings) -> Task<Message> {
    let id = app.registry.reserve(role);
    Task::done(Message::NewLayerShell { settings, id })
}

fn despawn(app: &mut App, role: Role) -> Task<Message> {
    let id = app.registry.get(role);
    app.registry.set(role, None);
    match id {
        Some(id) => iced::window::close(id),
        None => Task::none(),
    }
}

fn panel_settings(app: &App) -> NewLayerShellSettings {
    let bar = &app.cfg.bar;
    NewLayerShellSettings {
        size: panel_size(app),
        layer: Layer::Overlay,
        anchor: Anchor::Top,
        exclusive_zone: Some(-1),
        margin: Some(Margin {
            top: (bar.margin + bar.height) as i32,
            ..Margin::default()
        }),
        keyboard_interactivity: KeyboardInteractivity::Exclusive,
        output_option: output_option(&bar.output),
        events_transparent: false,
        namespace: Some(PANEL_NAMESPACE.to_owned()),
        blur_option: BlurOption::FullRegion,
    }
}

fn scrim_settings(app: &App) -> NewLayerShellSettings {
    let bar = &app.cfg.bar;
    NewLayerShellSettings {
        size: LayerSize::FILL,
        layer: Layer::Top,
        anchor: Anchor::all(),
        exclusive_zone: Some(-1),
        margin: Some(Margin {
            top: (bar.margin + bar.height) as i32,
            ..Margin::default()
        }),
        keyboard_interactivity: KeyboardInteractivity::None,
        output_option: output_option(&bar.output),
        events_transparent: false,
        namespace: Some(SCRIM_NAMESPACE.to_owned()),
        blur_option: BlurOption::None,
    }
}

/// Panel and scrim settings are pure config plus panel state; exposed for tests.
#[cfg(test)]
pub(crate) fn test_settings(app: &App) -> (NewLayerShellSettings, NewLayerShellSettings) {
    (panel_settings(app), scrim_settings(app))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::tabs::Tab;

    #[test]
    fn reserve_replaces_an_existing_reservation() {
        let mut registry = Registry::default();
        let first = registry.reserve(Role::Panel);
        let second = registry.reserve(Role::Panel);
        assert_ne!(first, second);
        assert_eq!(registry.role(first), None);
        assert_eq!(registry.role(second), Some(Role::Panel));
        assert!(registry.has_pending(Role::Panel));
    }

    #[test]
    fn set_none_drops_a_reservation_for_the_role() {
        let mut registry = Registry::default();
        let id = registry.reserve(Role::Scrim);
        registry.set(Role::Scrim, None);
        assert_eq!(registry.role(id), None);
        assert!(!registry.has_pending(Role::Scrim));
    }

    #[test]
    fn cancel_drops_a_reservation() {
        let mut registry = Registry::default();
        let id = registry.reserve(Role::Panel);
        registry.cancel(id);
        assert_eq!(registry.role(id), None);
        assert!(!registry.has_pending(Role::Panel));
    }

    #[test]
    fn appearing_surface_moves_from_reserved_to_mapped() {
        let mut registry = Registry::default();
        let id = registry.reserve(Role::Panel);
        registry.set(Role::Panel, Some(id));
        assert_eq!(registry.get(Role::Panel), Some(id));
        assert!(!registry.has_pending(Role::Panel));
    }

    #[test]
    fn panel_size_follows_the_lyrics_height() {
        let mut app = App::new(Config::default());
        app.panel.open_tab(Tab::Music);
        let normal = panel_size(&app);
        app.panel.lyrics = true;
        assert_ne!(normal, panel_size(&app));
    }

    #[test]
    fn panel_and_scrim_settings_do_not_reserve_space() {
        let app = App::new(Config::default());
        let (panel, scrim) = test_settings(&app);
        assert_eq!(panel.exclusive_zone, Some(-1));
        assert_eq!(scrim.exclusive_zone, Some(-1));
        assert_eq!(panel.margin.map(|margin| margin.top), Some(44));
        assert_eq!(scrim.margin.map(|margin| margin.top), Some(44));
        assert_eq!(panel.layer, Layer::Overlay);
        assert_eq!(scrim.layer, Layer::Top);
        assert_eq!(panel.anchor, Anchor::Top);
        assert_eq!(scrim.anchor, Anchor::all());
        assert_eq!(
            panel.keyboard_interactivity,
            KeyboardInteractivity::Exclusive
        );
        assert_eq!(panel.namespace.as_deref(), Some(PANEL_NAMESPACE));
        assert_eq!(scrim.namespace.as_deref(), Some(SCRIM_NAMESPACE));
    }
}
