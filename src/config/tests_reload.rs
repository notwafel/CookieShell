//! Live reload classification for every appearance field.

use super::*;

#[test]
fn appearance_fields_reload_live() {
    type Edit = fn(&mut Config);
    let edits: &[(&str, Edit)] = &[
        ("colors.palette", |c| {
            c.appearance.colors.palette = "navy".into()
        }),
        ("colors.wallpaper", |c| {
            c.appearance.colors.wallpaper = "/tmp/wall.png".into()
        }),
        ("fonts.size_percent", |c| {
            c.appearance.fonts.size_percent = 120
        }),
        ("fonts.emphasized_headings", |c| {
            c.appearance.fonts.emphasized_headings = true
        }),
        ("fonts.rounded_letters", |c| {
            c.appearance.fonts.rounded_letters = true
        }),
        ("fonts.titles", |c| {
            c.appearance.fonts.titles = "Fira Sans".into()
        }),
        ("fonts.text", |c| {
            c.appearance.fonts.text = "Fira Sans".into()
        }),
        ("fonts.descriptions", |c| {
            c.appearance.fonts.descriptions = "Fira Sans".into()
        }),
        ("fonts.numbers", |c| {
            c.appearance.fonts.numbers = "Fira Sans".into()
        }),
        ("fonts.monospace", |c| {
            c.appearance.fonts.monospace = "Iosevka".into()
        }),
        ("fonts.icons", |c| {
            c.appearance.fonts.icons = "Iosevka".into()
        }),
        ("shapes.shape", |c| {
            c.appearance.shapes.shape = "cookie 6".into()
        }),
        ("shapes.corners", |c| c.appearance.shapes.corners = 1.5),
        ("components.icons_in_switches", |c| {
            c.appearance.components.icons_in_switches = false
        }),
        ("components.slider_thickness", |c| {
            c.appearance.components.slider_thickness = 1.5
        }),
        ("components.wavy_progress", |c| {
            c.appearance.components.wavy_progress = false
        }),
        ("components.progress_thickness", |c| {
            c.appearance.components.progress_thickness = 8
        }),
        ("cursors.size", |c| c.appearance.cursors.size = 32),
        ("cursors.theme", |c| {
            c.appearance.cursors.theme = "Bibata".into()
        }),
        ("windows.border", |c| c.appearance.windows.border = 2),
        ("windows.corner_radius", |c| {
            c.appearance.windows.corner_radius = 22
        }),
        ("windows.shadows", |c| c.appearance.windows.shadows = false),
        ("windows.shadow_thickness", |c| {
            c.appearance.windows.shadow_thickness = 20
        }),
        ("windows.shadow_intensity", |c| {
            c.appearance.windows.shadow_intensity = 30
        }),
        ("windows.shell_shadows", |c| {
            c.appearance.windows.shell_shadows = false
        }),
        ("windows.shell_bar", |c| {
            c.appearance.windows.shell_bar = true
        }),
        ("windows.shell_panels", |c| {
            c.appearance.windows.shell_panels = false
        }),
        ("windows.shell_widgets", |c| {
            c.appearance.windows.shell_widgets = false
        }),
        ("windows.shell_notifications", |c| {
            c.appearance.windows.shell_notifications = false
        }),
        ("windows.shell_thickness", |c| {
            c.appearance.windows.shell_thickness = 14
        }),
        ("windows.shell_intensity", |c| {
            c.appearance.windows.shell_intensity = 33
        }),
    ];

    let old = Config::default();
    for (field, edit) in edits {
        let mut new = old.clone();
        edit(&mut new);
        assert_ne!(old, new, "{field} must actually change");
        assert_eq!(reload_kind(&old, &new), ReloadKind::Live, "{field}");
    }
}
