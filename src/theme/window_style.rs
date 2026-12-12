//! Window and shell-surface styling from `[appearance.windows]`.

use crate::config::Windows as WindowsConfig;

use iced::{Color, Shadow, Vector};

/// CookieShell window borders, corners and shadows.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowStyle {
    pub border: f32,
    pub corner_radius: f32,
    pub shadows: bool,
    pub shadow_thickness: f32,
    pub shadow_intensity: f32,
    pub shell_shadows: bool,
    pub shell_bar: bool,
    pub shell_panels: bool,
    pub shell_widgets: bool,
    pub shell_notifications: bool,
    pub shell_thickness: f32,
    pub shell_intensity: f32,
}

/// Effective shell-surface shadows; every sub-shadow is off when the master
/// switch is off, so the stored choices survive without drawing anything.
#[derive(Debug, Clone, PartialEq)]
pub struct ShellShadows {
    pub bar: bool,
    pub panels: bool,
    pub widgets: bool,
    pub notifications: bool,
    pub thickness: f32,
    pub intensity: f32,
}

impl ShellShadows {
    /// Shadow opacity for shell surfaces, `intensity / 100 × 0.45`.
    pub fn alpha(&self) -> f32 {
        self.intensity / 100.0 * 0.45
    }

    /// Whether any shell surface would draw a shadow.
    pub fn any(&self) -> bool {
        self.bar || self.panels || self.widgets || self.notifications
    }

    /// Shadow for one shell surface; `enabled` is its sub-toggle, already gated
    /// by the master switch. A disabled surface gets a transparent shadow so
    /// callers can assign it unconditionally.
    pub fn shadow(&self, enabled: bool, margin: f32) -> Shadow {
        if !enabled {
            return Shadow::default();
        }
        let (offset, blur) = WindowStyle::shadow_geometry(self.thickness, margin);
        Shadow {
            color: Color {
                a: self.alpha(),
                ..Color::BLACK
            },
            offset: Vector::new(0.0, offset),
            blur_radius: blur,
        }
    }
}

impl WindowStyle {
    /// Unfocused preview windows draw a weaker shadow than the focused one.
    pub const UNFOCUSED_ALPHA: f32 = 0.6;
    pub const UNFOCUSED_THICKNESS: f32 = 0.75;

    /// Shadow opacity, `intensity / 100 × 0.45`; callers also check
    /// [`WindowStyle::shadows`].
    pub fn shadow_alpha(&self) -> f32 {
        self.shadow_intensity / 100.0 * 0.45
    }

    /// Offset and blur for a shadow of `thickness`, kept inside `margin` so it
    /// is not clipped. Shared by the settings frame and the Windows preview.
    pub fn shadow_geometry(thickness: f32, margin: f32) -> (f32, f32) {
        let offset = (thickness * 0.5).min(margin / 2.0);
        let blur = (thickness - offset).clamp(0.0, margin - offset);
        (offset, blur)
    }

    /// Shell shadows that actually draw; all off when the master switch is off.
    pub fn shell(&self) -> ShellShadows {
        if !self.shell_shadows {
            return ShellShadows {
                bar: false,
                panels: false,
                widgets: false,
                notifications: false,
                thickness: 0.0,
                intensity: 0.0,
            };
        }
        ShellShadows {
            bar: self.shell_bar,
            panels: self.shell_panels,
            widgets: self.shell_widgets,
            notifications: self.shell_notifications,
            thickness: self.shell_thickness,
            intensity: self.shell_intensity,
        }
    }
}

/// Clamp `[appearance.windows]` into ranges the shell can draw.
pub fn resolve(config: &WindowsConfig) -> WindowStyle {
    let defaults = WindowsConfig::default();
    WindowStyle {
        border: px(config.border as f32, 8.0, defaults.border as f32),
        corner_radius: px(
            config.corner_radius as f32,
            32.0,
            defaults.corner_radius as f32,
        ),
        shadows: config.shadows,
        shadow_thickness: px(
            config.shadow_thickness as f32,
            32.0,
            defaults.shadow_thickness as f32,
        ),
        shadow_intensity: percent(
            config.shadow_intensity as f32,
            defaults.shadow_intensity as f32,
        ),
        shell_shadows: config.shell_shadows,
        // S9 reads the flat fields; the master switch gates each sub-shadow.
        shell_bar: config.shell_shadows && config.shell_bar,
        shell_panels: config.shell_shadows && config.shell_panels,
        shell_widgets: config.shell_shadows && config.shell_widgets,
        shell_notifications: config.shell_shadows && config.shell_notifications,
        shell_thickness: px(
            config.shell_thickness as f32,
            32.0,
            defaults.shell_thickness as f32,
        ),
        shell_intensity: percent(
            config.shell_intensity as f32,
            defaults.shell_intensity as f32,
        ),
    }
}

/// Clamp a finite value into `0..=max`; a non-finite value becomes `fallback`.
fn px(value: f32, max: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, max)
    } else {
        fallback
    }
}

/// Clamp a finite percentage into `0..=100`; non-finite becomes `fallback`.
fn percent(value: f32, fallback: f32) -> f32 {
    px(value, 100.0, fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn windows() -> WindowsConfig {
        WindowsConfig::default()
    }

    #[test]
    fn resolve_keeps_values_inside_the_ranges() {
        let mut config = windows();
        config.border = 3;
        config.corner_radius = 22;
        config.shadow_thickness = 20;
        config.shadow_intensity = 70;
        config.shell_thickness = 24;
        config.shell_intensity = 35;

        let style = resolve(&config);
        assert_eq!(style.border, 3.0);
        assert_eq!(style.corner_radius, 22.0);
        assert_eq!(style.shadow_thickness, 20.0);
        assert_eq!(style.shadow_intensity, 70.0);
        assert_eq!(style.shell_thickness, 24.0);
        assert_eq!(style.shell_intensity, 35.0);
    }

    #[test]
    fn resolve_clamps_out_of_range_values() {
        let mut config = windows();
        config.border = 99;
        config.corner_radius = 99;
        config.shadow_thickness = 99;
        config.shadow_intensity = 400;
        config.shell_thickness = 99;
        config.shell_intensity = -5;

        let style = resolve(&config);
        assert_eq!(style.border, 8.0);
        assert_eq!(style.corner_radius, 32.0);
        assert_eq!(style.shadow_thickness, 32.0);
        assert_eq!(style.shadow_intensity, 100.0);
        assert_eq!(style.shell_thickness, 32.0);
        assert_eq!(style.shell_intensity, 0.0);
    }

    #[test]
    fn non_finite_values_fall_back_to_the_given_default() {
        // The config stores integers, so the clamp helpers are the only way a
        // NaN or infinity can reach the style. A nonzero fallback proves it is
        // used instead of a clamp of the non-finite value.
        assert_eq!(px(f32::NAN, 8.0, 5.0), 5.0);
        assert_eq!(px(f32::INFINITY, 32.0, 21.0), 21.0);
        assert_eq!(px(f32::NEG_INFINITY, 32.0, 13.0), 13.0);
        assert_eq!(percent(f32::NAN, 42.0), 42.0);
        assert_eq!(percent(f32::INFINITY, 60.0), 60.0);
        assert_eq!(px(99.0, 32.0, 13.0), 32.0, "finite values clamp");
    }

    #[test]
    fn shadow_geometry_stays_inside_the_margin() {
        assert_eq!(WindowStyle::shadow_geometry(0.0, 16.0), (0.0, 0.0));
        assert_eq!(WindowStyle::shadow_geometry(12.0, 16.0), (6.0, 6.0));
        assert_eq!(WindowStyle::shadow_geometry(32.0, 16.0), (8.0, 8.0));
        for thickness in [0.0, 12.0, 32.0] {
            let (offset, blur) = WindowStyle::shadow_geometry(thickness, 16.0);
            assert!(offset + blur <= 16.0);
        }
    }

    #[test]
    fn shadow_alpha_scales_with_intensity() {
        let mut style = resolve(&windows());
        style.shadow_intensity = 0.0;
        assert_eq!(style.shadow_alpha(), 0.0);
        style.shadow_intensity = 60.0;
        assert!((style.shadow_alpha() - 0.27).abs() < 0.0001);
        style.shadow_intensity = 100.0;
        assert!((style.shadow_alpha() - 0.45).abs() < 0.0001);
    }

    #[test]
    fn disabling_shell_shadows_zeroes_every_sub_shadow() {
        let mut config = windows();
        config.shell_shadows = false;
        config.shell_bar = true;
        config.shell_panels = true;
        config.shell_widgets = true;
        config.shell_notifications = true;

        // S9 reads the flat fields, so the master switch must gate them.
        let style = resolve(&config);
        assert!(!style.shell_bar);
        assert!(!style.shell_panels);
        assert!(!style.shell_widgets);
        assert!(!style.shell_notifications);

        let shell = style.shell();
        assert!(!shell.any());
        assert_eq!(shell.thickness, 0.0);
        assert_eq!(shell.alpha(), 0.0);
    }

    #[test]
    fn enabled_shell_shadows_keep_their_sub_toggles() {
        let mut config = windows();
        config.shell_shadows = true;
        config.shell_bar = true;
        config.shell_panels = false;
        config.shell_widgets = true;
        config.shell_notifications = false;
        config.shell_intensity = 45;

        let style = resolve(&config);
        assert!(style.shell_bar);
        assert!(!style.shell_panels);
        assert!(style.shell_widgets);
        assert!(!style.shell_notifications);

        let shell = style.shell();
        assert!(shell.any());
        assert!((shell.alpha() - 0.2025).abs() < 0.0001);
    }

    #[test]
    fn shell_shadow_follows_its_sub_toggle() {
        let mut config = windows();
        config.shell_shadows = true;
        config.shell_panels = false;
        let style = resolve(&config);
        let shell = style.shell();
        assert_eq!(shell.shadow(shell.panels, 12.0).color.a, 0.0);

        config.shell_panels = true;
        let style = resolve(&config);
        let shell = style.shell();
        assert!(shell.shadow(shell.panels, 12.0).color.a > 0.0);
    }
}
