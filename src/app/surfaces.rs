//! Which window id belongs to which surface role, plus panel lifecycle.

use std::collections::{HashMap, HashSet};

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
/// Namespace for the shared menu surface.
pub const MENU_NAMESPACE: &str = "cookieshell-menu";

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
    /// Ids asked to close; a late `ShellAppeared` must not adopt them.
    closing: HashSet<Id>,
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

    /// The reserved id for a surface that has not appeared yet.
    pub fn pending(&self, role: Role) -> Option<Id> {
        self.reserved
            .iter()
            .find_map(|(id, pending)| (*pending == role).then_some(*id))
    }

    pub fn has_pending(&self, role: Role) -> bool {
        self.pending(role).is_some()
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

    /// Remove every id for `role`, mapped and pending, in close order.
    pub fn take_role(&mut self, role: Role) -> Vec<Id> {
        let mut ids = Vec::new();
        if let Some(id) = self.ids.remove(&role) {
            ids.push(id);
        }
        self.reserved.retain(|id, pending| {
            if *pending == role {
                ids.push(*id);
                false
            } else {
                true
            }
        });
        ids
    }

    /// Remember that `id` was asked to close before it appeared.
    pub fn tombstone(&mut self, id: Id) {
        self.closing.insert(id);
    }

    pub fn is_closing(&self, id: Id) -> bool {
        self.closing.contains(&id)
    }

    /// Drop the tombstone once the id has appeared or closed.
    pub fn clear_closing(&mut self, id: Id) {
        self.closing.remove(&id);
    }
}

/// What to do with a shell that just appeared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShellAction {
    /// Map the id to this role.
    Map(Role),
    /// The surface is stale; close it and leave the registry empty.
    Close,
    /// Unknown shell before the bar exists: wait for the boot fallback.
    Ignore,
}

/// Decide a newly appeared shell's fate from current state.
pub(crate) fn appeared_action(app: &App, id: Id) -> ShellAction {
    if app.registry.is_closing(id) {
        return ShellAction::Close;
    }
    if let Some(role) = app.registry.role(id) {
        let open = match role {
            Role::Bar => true,
            Role::Panel => app.panel.open,
            Role::Menu => app.menu.open,
            Role::Scrim => app.panel.open || app.menu.open,
        };
        if open {
            ShellAction::Map(role)
        } else {
            ShellAction::Close
        }
    } else if app.registry.get(Role::Bar).is_some() {
        // Defensive: nothing may stay mapped without a role once the bar exists.
        ShellAction::Close
    } else if !app.registry.has_pending(Role::Bar) {
        ShellAction::Map(Role::Bar)
    } else {
        ShellAction::Ignore
    }
}

/// Open the panel and its scrim, scrim first; an open menu closes.
pub fn open_panel(app: &mut App) -> Task<Message> {
    if app.registry.get(Role::Panel).is_some() || app.registry.has_pending(Role::Panel) {
        return Task::none();
    }
    let mut task = Task::none();
    if app.menu.open {
        app.menu.open = false;
        task = task.chain(close_role(app, Role::Menu));
    }
    task.chain(ensure_scrim(app))
        .chain(spawn(app, Role::Panel, panel_settings(app)))
}

/// Open (or resize) the menu surface, closing the panel but keeping the scrim.
pub fn open_menu(app: &mut App) -> Task<Message> {
    let mut task = Task::none();
    if app.panel.open {
        app.panel.close();
        task = task.chain(close_role(app, Role::Panel));
    }
    task = task.chain(ensure_scrim(app));

    if app.registry.get(Role::Menu).is_some() || app.registry.has_pending(Role::Menu) {
        task.chain(resize_menu(app))
    } else {
        task.chain(spawn(app, Role::Menu, menu_settings(app)))
    }
}

/// Close the panel, the menu and the scrim; pending surfaces are closed too.
pub fn close_overlays(app: &mut App) -> Task<Message> {
    close_role(app, Role::Panel)
        .chain(close_role(app, Role::Menu))
        .chain(close_role(app, Role::Scrim))
}

/// Resize the mapped panel to the current tab height.
pub fn resize_panel(app: &mut App) -> Task<Message> {
    let Some(request) = resize_request(app) else {
        return Task::none();
    };
    Task::batch([
        Task::done(Message::LayoutChange {
            id: request.id,
            anchor: Anchor::Top,
            size: panel_size(app),
        }),
        Task::done(Message::MarginChange {
            id: request.id,
            margin: panel_margin(app),
        }),
    ])
}

/// Panel resize request: target id and the current tab's surface height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LayoutRequest {
    pub id: Id,
    pub height: u16,
}

/// The resize decision for a mapped panel, if one exists.
pub(crate) fn resize_request(app: &App) -> Option<LayoutRequest> {
    let id = app.registry.get(Role::Panel)?;
    Some(LayoutRequest {
        id,
        height: app.panel.height(),
    })
}

/// Resize the mapped menu to the current entry set.
pub fn resize_menu(app: &mut App) -> Task<Message> {
    let Some(id) = app.registry.get(Role::Menu) else {
        return Task::none();
    };
    Task::batch([
        Task::done(Message::LayoutChange {
            id,
            anchor: Anchor::Top | Anchor::Right,
            size: menu_size(app),
        }),
        Task::done(Message::MarginChange {
            id,
            margin: menu_margin(app),
        }),
    ])
}

/// Extra layer-surface margin for a shadowed panel/menu, in pixels.
fn shadow_inset(app: &App) -> i32 {
    i32::from(crate::surfaces::shadow_margin(&app.theme))
}

/// Panel margin: the top stays flush with the bar; only the bottom grows.
fn panel_margin(app: &App) -> Margin {
    let bar = &app.cfg.bar;
    Margin {
        top: (bar.margin + bar.height) as i32,
        ..Margin::default()
    }
}

/// Menu margin: the top stays flush with the bar; the right grows.
fn menu_margin(app: &App) -> Margin {
    let bar = &app.cfg.bar;
    Margin {
        top: (bar.margin + bar.height) as i32,
        right: -shadow_inset(app),
        ..Margin::default()
    }
}

/// Surface size for the current menu state.
pub fn menu_size(app: &App) -> LayerSize {
    let inset = u32::from(crate::surfaces::shadow_margin(&app.theme));
    LayerSize::px(
        u32::from(crate::surfaces::menu::WIDTH) + inset * 2,
        u32::from(crate::surfaces::menu::surface_height(&app.menu)).max(1) + inset,
    )
}

/// Surface size for the current tab and lyrics mode.
pub fn panel_size(app: &App) -> LayerSize {
    let inset = u32::from(crate::surfaces::shadow_margin(&app.theme));
    LayerSize::px(
        app.cfg.island.width_expanded.max(1) + inset * 2,
        u32::from(app.panel.height()).max(1) + inset,
    )
}

/// Output for every surface: the bar's configured output.
pub fn output_option(output: &str) -> OutputOption {
    match output {
        "" | "auto" => OutputOption::Active,
        name => OutputOption::OutputName(name.to_owned()),
    }
}

/// Spawn the scrim if neither a mapped nor a pending one exists.
fn ensure_scrim(app: &mut App) -> Task<Message> {
    if app.registry.get(Role::Scrim).is_some() || app.registry.has_pending(Role::Scrim) {
        Task::none()
    } else {
        spawn(app, Role::Scrim, scrim_settings(app))
    }
}

fn spawn(app: &mut App, role: Role, settings: NewLayerShellSettings) -> Task<Message> {
    let id = app.registry.reserve(role);
    Task::done(Message::NewLayerShell { settings, id })
}

fn close_role(app: &mut App, role: Role) -> Task<Message> {
    let ids = app.registry.take_role(role);
    let mut task = Task::none();
    for id in ids {
        app.registry.tombstone(id);
        task = task.chain(iced::window::close(id));
    }
    task
}

fn panel_settings(app: &App) -> NewLayerShellSettings {
    let bar = &app.cfg.bar;
    NewLayerShellSettings {
        size: panel_size(app),
        layer: Layer::Overlay,
        anchor: Anchor::Top,
        exclusive_zone: Some(-1),
        margin: Some(panel_margin(app)),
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

fn menu_settings(app: &App) -> NewLayerShellSettings {
    let bar = &app.cfg.bar;
    NewLayerShellSettings {
        size: menu_size(app),
        layer: Layer::Overlay,
        anchor: Anchor::Top | Anchor::Right,
        exclusive_zone: Some(-1),
        margin: Some(menu_margin(app)),
        keyboard_interactivity: KeyboardInteractivity::Exclusive,
        output_option: output_option(&bar.output),
        events_transparent: false,
        namespace: Some(MENU_NAMESPACE.to_owned()),
        blur_option: BlurOption::FullRegion,
    }
}

/// Panel, scrim and menu settings are pure config plus state; exposed for tests.
#[cfg(test)]
pub(crate) fn test_settings(
    app: &App,
) -> (
    NewLayerShellSettings,
    NewLayerShellSettings,
    NewLayerShellSettings,
) {
    (panel_settings(app), scrim_settings(app), menu_settings(app))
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
    fn take_role_returns_mapped_then_pending_ids() {
        let mut registry = Registry::default();
        let mapped = Id::unique();
        registry.set(Role::Panel, Some(mapped));
        let pending = registry.reserve(Role::Panel);
        assert_eq!(registry.take_role(Role::Panel), vec![mapped, pending]);
        assert_eq!(registry.get(Role::Panel), None);
        assert!(!registry.has_pending(Role::Panel));
        assert!(registry.take_role(Role::Panel).is_empty());
    }

    #[test]
    fn tombstoned_id_is_closed_before_any_fallback() {
        let mut app = App::new(Config::default());
        let id = Id::unique();
        app.registry.tombstone(id);
        assert_eq!(appeared_action(&app, id), ShellAction::Close);
    }

    #[test]
    fn resize_request_requires_a_mapped_panel() {
        let mut app = App::new(Config::default());
        assert_eq!(resize_request(&app), None);
        let id = app.registry.reserve(Role::Panel);
        assert_eq!(resize_request(&app), None);
        app.registry.set(Role::Panel, Some(id));
        assert_eq!(resize_request(&app).map(|request| request.id), Some(id));
    }

    #[test]
    fn opening_the_panel_reserves_the_scrim_too() {
        let mut app = App::new(Config::default());
        app.panel.open = true;
        let _ = open_panel(&mut app);
        assert!(app.registry.has_pending(Role::Scrim));
        assert!(app.registry.has_pending(Role::Panel));
    }

    #[test]
    fn opening_the_menu_reserves_the_scrim_and_closes_the_panel() {
        let mut app = App::new(Config::default());
        app.panel.open = true;
        app.registry.set(Role::Panel, Some(Id::unique()));
        // Exercise the real path: the surface helper must close the panel while
        // `panel.open` is still true.
        let _ = app.update(crate::app::Message::OpenPowerMenu);
        assert!(app.menu.open);
        assert!(app.registry.has_pending(Role::Menu));
        assert!(app.registry.has_pending(Role::Scrim));
        assert_eq!(app.registry.get(Role::Panel), None);
        assert!(!app.panel.open);
    }

    #[test]
    fn reserved_panel_is_closed_while_panel_state_is_closed() {
        let mut app = App::new(Config::default());
        let id = app.registry.reserve(Role::Panel);
        assert_eq!(appeared_action(&app, id), ShellAction::Close);
        app.panel.open = true;
        assert_eq!(appeared_action(&app, id), ShellAction::Map(Role::Panel));
    }

    #[test]
    fn reserved_menu_is_closed_while_menu_state_is_closed() {
        let mut app = App::new(Config::default());
        let id = app.registry.reserve(Role::Menu);
        assert_eq!(appeared_action(&app, id), ShellAction::Close);
        app.menu.open = true;
        assert_eq!(appeared_action(&app, id), ShellAction::Map(Role::Menu));
    }

    #[test]
    fn reserved_scrim_maps_while_either_overlay_is_open() {
        let mut app = App::new(Config::default());
        let id = app.registry.reserve(Role::Scrim);
        assert_eq!(appeared_action(&app, id), ShellAction::Close);
        app.menu.open = true;
        assert_eq!(appeared_action(&app, id), ShellAction::Map(Role::Scrim));
        app.menu.open = false;
        app.panel.open = true;
        assert_eq!(appeared_action(&app, id), ShellAction::Map(Role::Scrim));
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
        let (panel, scrim, _menu) = test_settings(&app);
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

    #[test]
    fn menu_settings_anchor_right_and_size_from_entries() {
        let mut app = App::new(Config::default());
        app.menu = crate::views::right::power::menu(&app);
        let (_, _, menu) = test_settings(&app);
        assert_eq!(menu.anchor, Anchor::Top | Anchor::Right);
        assert_eq!(menu.size, LayerSize::px(280 + 32, 24 + 5 * 36 + 16));
        assert_eq!(menu.margin.map(|margin| margin.top), Some(44));
        assert_eq!(menu.margin.map(|margin| margin.right), Some(-16));
        assert_eq!(menu.exclusive_zone, Some(-1));
        assert_eq!(menu.layer, Layer::Overlay);
        assert_eq!(
            menu.keyboard_interactivity,
            KeyboardInteractivity::Exclusive
        );
        assert_eq!(menu.namespace.as_deref(), Some(MENU_NAMESPACE));
        assert_eq!(menu.blur_option, BlurOption::FullRegion);
    }

    #[test]
    fn menu_size_grows_with_the_slider() {
        let mut app = App::new(Config::default());
        app.menu = crate::views::right::status::menu(&app);
        let with_slider = menu_size(&app);
        app.menu.slider = None;
        assert_ne!(with_slider, menu_size(&app));
    }

    #[test]
    fn shadowed_panel_and_menu_reserve_the_shadow_margin() {
        let app = App::new(Config::default());
        let inset = u32::from(crate::surfaces::SHADOW_MARGIN);
        let bar_bottom = (app.cfg.bar.margin + app.cfg.bar.height) as i32;

        assert_eq!(
            panel_size(&app),
            LayerSize::px(
                app.cfg.island.width_expanded + inset * 2,
                u32::from(app.panel.height()) + inset,
            )
        );
        // Regression: the top gutter must not overlap the bar.
        assert_eq!(panel_margin(&app).top, bar_bottom);

        assert_eq!(
            menu_size(&app),
            LayerSize::px(
                u32::from(crate::surfaces::menu::WIDTH) + inset * 2,
                u32::from(crate::surfaces::menu::surface_height(&app.menu)) + inset,
            )
        );
        assert_eq!(menu_margin(&app).top, bar_bottom);
        assert_eq!(menu_margin(&app).right, -(inset as i32));
    }

    #[test]
    fn zero_thickness_restores_the_old_size_and_margins() {
        let mut cfg = Config::default();
        cfg.appearance.windows.shell_thickness = 0;
        let app = App::new(cfg);

        assert_eq!(
            panel_size(&app),
            LayerSize::px(app.cfg.island.width_expanded, u32::from(app.panel.height()),)
        );
        assert_eq!(panel_margin(&app).top, 44);

        assert_eq!(
            menu_size(&app),
            LayerSize::px(
                u32::from(crate::surfaces::menu::WIDTH),
                u32::from(crate::surfaces::menu::surface_height(&app.menu)),
            )
        );
        assert_eq!(menu_margin(&app).top, 44);
        assert_eq!(menu_margin(&app).right, 0);
    }

    #[test]
    fn shell_shadows_off_restores_the_old_size_and_margins() {
        let mut cfg = Config::default();
        cfg.appearance.windows.shell_shadows = false;
        let app = App::new(cfg);

        assert_eq!(
            panel_size(&app),
            LayerSize::px(app.cfg.island.width_expanded, u32::from(app.panel.height()),)
        );
        assert_eq!(panel_margin(&app).top, 44);

        assert_eq!(
            menu_size(&app),
            LayerSize::px(
                u32::from(crate::surfaces::menu::WIDTH),
                u32::from(crate::surfaces::menu::surface_height(&app.menu)),
            )
        );
        assert_eq!(menu_margin(&app).top, 44);
        assert_eq!(menu_margin(&app).right, 0);
    }
}
