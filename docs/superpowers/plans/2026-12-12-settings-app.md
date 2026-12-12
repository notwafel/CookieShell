# CookieShell Settings — implementation plan

Date: 2026-12-12. Scope: a separate settings app (`cookieshell-settings`) launched with
the `SUPER+S` shortcut, writing the same `config.toml` the shell reads (hot reload from Task 18).

## Rules

- Rust + iced 0.14 + `iced_exwlshell` (a normal xdg window, not layer shell). No new crates.
- Look: transparent + blur, Material 3, consistent with the Dynamic Island. Our own design system
  (`src/bin/settings/design.rs`): tokens for spacing, typography, radii and shadows.
- File ≤ 300 lines; the binary's `main.rs` ≤ 120.
- Every change writes the config atomically (temp + rename) after a 400 ms debounce, with a
  `<config>.bak` backup on the first save of the session.
- The app reads and writes **the same** `config::Config`; new sections are `#[serde(default)]`,
  so an old config without them keeps working.
- Window: 1180×760, CSD, `app_id = "cookieshell-settings"`, `BlurOption::FullRegion`.
  `Escape` closes it. Closing the window ends the process.
- Profile: `$USER` + `~/.face` (read); choosing a photo copies the file to `~/.face` and `~/.face.icon`.
  The modal shows the avatar, the user name and a "Change photo" button.
- Left rail: avatar, Home (default), separator, Wallpaper (inactive — does nothing for now),
  Appearance, Desktop.
- "Floating": a normal xdg window, no tiling; on driftwm windows lie freely on the canvas anyway.

## Decisions

- **Palettes** are data, not UI code: `src/theme/palette.rs` with 40 names from the screenshot (+ gray default + `dynamic`).
  `[appearance.colors] palette = "navy"`; explicit colors in `[bar]` take precedence.
  `palette = "dynamic"` computes the palette from the wallpaper (`[appearance.colors] wallpaper = "<path>"`).
- **Dynamic** (like DarkShadowShell `test/all-branches`): sample the image, group pixels by
  hue, pick the accent with the best contrast against the background; no file → gray default.
  Our own implementation on `image` (already a dependency), no new crates.
- **Fonts**: the list from `fc-list` (fallback: an empty list + a message). Live previews through
  `Font::with_name`. The shell applies fonts through `Theme::font(kind)` in the bar/island/panel/menu.
- **Shapes**: 36 shapes drawn with `canvas` (circle, square, flower, cookie 4/6/7/9/12,
  burst, soft burst, boom, puffy…). The shape applies to the avatar, the weather icon and the music artwork.
  The island stays a rounded rectangle (the blur region is rectangular).
  Corners: a 0.5–2.0 multiplier, 1.0 = Material 3.
- **Components**: icons in switches, chips, slider thickness, wavy progress + thickness,
  a button preview. The shell applies the slider thickness (volume) and wavy progress (Music).
- **Cursors**: a theme list from `~/.icons`, `~/.local/share/icons`, `/usr/share/icons`
  (the `cursors/` directory), size 16–48 (default 24). Written to `~/.config/cookieshell/env`
  (`XCURSOR_THEME`, `XCURSOR_SIZE`); the shell exports them to child processes. Fully applied
  after a relogin — the UI says so plainly.
- **Windows**: applies to **CookieShell windows** (bar, panel, menu, settings): border thickness,
  radius, shadows and their sub-switches. Other apps' frames are driftwm — the UI says so plainly,
  we do not guess `window_rules` keys.
- **Terminal**: a preview from real `hostinfo`; Fastfetch (enabled on open, logo
  Distro/Cookie/None, info Everything/Main/Little, labels Words/Icons, theme colors) generates
  `~/.config/fastfetch/config.jsonc` + init for the selected shell (fish/zsh/bash, default fish)
  and appends a marked `source` block to the rc of the **selected** shell only (backup, idempotent).
- **Infinity Desktop**: `mode`, `snap_back`, `active_radius`, `idle_ms`, a desktop list editor
  (name, label, x, y, zoom; min 1). Writes to the existing `[desktops]` section.
- **SUPER+S**: `install.sh` adds the `[keybindings] "mod+s" = "spawn cookieshell-settings"` entry
  to the driftwm config (backup, marked block, TOML validation, `--no-driftwm` opt-out).
- **Save safety**: validate before writing (finite numbers, unique desktop names,
  ranges), write only known keys, never delete comments in someone else's files.
- **Config save**: all `config::*` structs get `Serialize`; the app writes the whole known
  config atomically (`temp` + `rename`), with a single `<config>.bak` backup per session. Comments
  in the file are not preserved — the README and the UI say so plainly. Unknown keys are reported by the loader anyway.
- **`[appearance.components]` keys** limited to the four that do something:
  `icons_in_switches`, `slider_thickness`, `wavy_progress`, `progress_thickness`. Chips and buttons
  are static previews in the UI, with no config keys.

## Tasks

### S1 — Foundation: config, palettes, binary, rail, Home, profile
Files: `src/config/appearance.rs`, `src/config/terminal.rs`, `src/config/mod.rs` (fields + defaults),
`src/theme/palette.rs`, `src/bin/settings/{main,app,message,design,rail,home,profile,save}.rs`,
`Cargo.toml` (`[[bin]]`).
Tests: palette lookup, config round-trip, save validation, avatar path, navigation.
Gate: test/clippy/fmt.

### S2 — Appearance > Themes (palettes + Dynamic)
Files: `src/bin/settings/pages/colors.rs`, `src/theme/dynamic.rs` (+ tests).
Tests: all 41 palettes present, accent contrast, dynamic choice on a synthetic image,
no file → default.

### S3 — Appearance > Fonts
Files: `src/bin/settings/pages/fonts.rs`, `src/bin/settings/fonts.rs` (fc-list, cache).
Tests: family parsing/dedup/sort, 80–140% size mapping, round-trip.

### S4 — Appearance > Shapes
Files: `src/bin/settings/pages/shapes.rs`, `src/bin/settings/shapes.rs` (canvas geometry).
Tests: all 36 names, petal count, radius scaling, round-trip.

### S5 — Appearance > Components and Cursors
Files: `src/bin/settings/pages/components.rs`, `src/bin/settings/pages/cursors.rs`,
`src/bin/settings/icons.rs` (theme scan), `src/util/env_file.rs`.
Tests: theme scan in a tempdir, size clamp, env contents, round-trip.

### S6 — Appearance > Windows
Files: `src/bin/settings/pages/windows.rs`, `src/theme/window_style.rs`.
Tests: style resolution, shadow clamp, round-trip.

### S7 — Desktop > Terminal + Fastfetch
Files: `src/bin/settings/pages/terminal.rs`, `src/bin/settings/fastfetch.rs`,
`src/util/rc_block.rs` (idempotent block).
Tests: JSON for every preset, block insert/remove, shell selection, hostinfo preview.

### S8 — Desktop > Infinity Desktop
Files: `src/bin/settings/pages/desktop.rs`.
Tests: add/remove/rename, validation, round-trip to `[desktops]`.

### S9 — Shell reads the look
Files: `src/theme.rs`, `src/views/*`, `src/surfaces/*`, `src/app/subs.rs`, `src/util/spawn.rs`.
Scope: fonts (bar/island/panel/menu), shape on the weather icon and artwork, volume slider thickness,
wavy progress in Music, surface shadows/borders, cursor env for child processes,
hot reload of those fields.
Tests: config→theme mapping, wave geometry, env in spawn.

### S10 — Documentation and integration
`README.md` (Settings section + `SUPER+S` snippet), `scripts/install.sh` (installs both binaries),
`doctor` (optionally: presence of the settings binary), final review of the whole branch.
