# CookieShell

A bar and panel for the [driftwm](https://github.com/driftwm/driftwm) compositor, written in Rust (iced + `iced_exwlshell`). No Quickshell, no QML. One `wlr-layer-shell` surface for the bar, separate surfaces for the panel, menu and scrim, with a transparent background blurred by the compositor.

driftwm IPC contract: `main` as of 2026-12-11. A missing field in the `state` reply is never a parse error.

## Installation

### Recommended: the install script

```sh
./scripts/install.sh
```

The script installs the build dependencies through the distribution package manager (`pacman`, `apt`, `dnf` or `zypper`), Rust through `rustup` when `cargo` is missing or older than 1.88, and driftwm when it is missing (from the AUR on Arch via `yay`/`paru`, otherwise built from source); builds both binaries in release mode; installs `cookieshell` and `cookieshell-settings` into `~/.local/bin`; creates a default config; then adds the `SUPER+S` shortcut and the cookieshell path to the driftwm autostart. The driftwm config is backed up first (`.bak-<date>`) and the result is validated as TOML when `python3` has a TOML parser (`tomllib` on 3.11+, or `tomli`); a failed validation restores the backup.

Options: `--no-deps` (do not install packages, Rust or driftwm), `--no-driftwm` (leave the driftwm config alone), `--dry-run`, `--prefix <dir>`, `--no-build`, `--uninstall`, `--purge`. `--help` prints everything. Installer tests: `./scripts/test-install.sh` (no Wayland or package manager needed).

If your driftwm version uses different key names than `[keybindings]`, remove the marked cookieshell block from the config and add the equivalents yourself (or use `--no-driftwm`).

### Manual

```sh
cargo build --release
install -Dm755 target/release/cookieshell ~/.local/bin/cookieshell
install -Dm755 target/release/cookieshell-settings ~/.local/bin/cookieshell-settings
```

Add the autostart and shortcut to the driftwm config yourself:

```toml
autostart = ["/home/your-user/.local/bin/cookieshell"]

# >>> cookieshell keybind >>>
[keybindings]
"mod+s" = "spawn /home/your-user/.local/bin/cookieshell-settings"
# <<< cookieshell keybind <<<
```

If the `autostart` array already exists, add the path to it; if `[keybindings]` already exists, add only the `"mod+s"` line. Both use absolute paths, so `~/.local/bin` does not need to be on `PATH`.

You can also start the shell from a terminal inside a Wayland session:

```sh
cookieshell
```

## Dependencies

CookieShell does not need `playerctl` — MPRIS is read directly through `zbus`. External programs are optional: a missing tool only hides the matching module (`doctor` reports `warn`).

Building needs `cargo` (Rust 1.88+), `pkg-config`, Wayland, xkbcommon and D-Bus headers, and `fontconfig`. `install.sh` installs them through the distribution package manager; manually that is e.g. `base-devel pkgconf wayland libxkbcommon dbus fontconfig` (Arch), `build-essential pkg-config libwayland-dev libxkbcommon-dev libdbus-1-dev fontconfig` (Debian/Ubuntu).

driftwm itself is installed by `install.sh` when missing: from the AUR (`driftwm`) on Arch when `yay` or `paru` is available, otherwise built from source (`git`, `make`, `cargo` and the driftwm build dependencies) and installed under `/usr/local`. On NixOS use the driftwm flake instead; `--no-deps` leaves driftwm alone.

| Program | Package (Arch) | Used for |
|---|---|---|
| `wpctl` | `wireplumber` | volume and mute (PipeWire) |
| `checkupdates` | `pacman-contrib` | update count in the About tab |
| `nm-connection-editor` | `network-manager-applet` | "Open network settings" from the Wi-Fi menu |
| `bluetoothctl` | `bluez-utils` | pairing new devices (button in the Bluetooth menu) |
| `fc-list` | `fontconfig` | font family list in the settings app |
| `zenity` | `zenity` | profile photo picker |

`install.sh` also tries to install those optional packages (except `checkupdates`, which is Arch-only); a package missing from the repositories ends with a warning, not an error.

Also required: driftwm with `wlr-layer-shell`, a session D-Bus (MPRIS, NetworkManager, BlueZ, StatusNotifierWatcher) and `XDG_RUNTIME_DIR`.

## Configuration

File: `$XDG_CONFIG_HOME/cookieshell/config.toml`, or `$HOME/.config/cookieshell/config.toml` without `XDG_CONFIG_HOME`. A missing file means the built-in defaults. Every section is optional; an unknown key is a log warning, not an error.

### Hot reload

The file is watched by `notify` (the parent directory, because editors save through rename). A burst of events is coalesced over 250 ms and ends in a single reload. A parse error keeps the last good config and logs the message once per unique text — the shell neither exits nor clears state.

Fields that require a surface restart keep their old value; the rest of the config still applies, and the log names the ignored fields. After a successful reload the island recomputes its width and every visible surface is redrawn. Changing `modules.tray.mode` restarts the tray subscription and closes an open tray menu.

Manually: `cookieshell msg reload` (same path, same rules).

### Reference table

The "Reload" column: `live` = applies without a restart, `restart` = the value stays old until the shell is restarted.

| Key | Type | Default | Reload |
|---|---|---|---|
| `bar.output` | string (`"auto"` or an output name) | `"auto"` | restart |
| `bar.hide_on_fullscreen` | bool | `true` | live |
| `bar.height` | u32 | `36` | restart |
| `bar.margin` | u32 | `8` | restart |
| `bar.padding` | u32 | `12` | live |
| `bar.radius` | u32 (override; `18` follows Appearance > Windows) | `18` | live |
| `bar.font` | string | `"Inter"` | restart |
| `bar.font_size` | f32 | `13.0` | restart |
| `bar.background` | string `#RRGGBBAA` | `"#1c1c1ecc"` | live |
| `bar.foreground` | string `#RRGGBBAA` | `"#f5f5f7"` | live |
| `bar.muted` | string `#RRGGBBAA` | `"#a1a1a6"` | live |
| `bar.accent` | string `#RRGGBBAA` | `"#8ab4ff"` | live |
| `bar.border` | string `#RRGGBBAA` (color; width from Appearance > Windows) | `"#ffffff1a"` | live |
| `island.width_collapsed` | u32 | `320` | restart |
| `island.width_expanded` | u32 | `640` | restart |
| `island.radius` | u32 | `22` | ignored (follows Appearance > Windows) |
| `island.show_weather` | bool | `true` | live |
| `island.show_volume` | bool | `true` | live |
| `island.tabs` | array of strings | `["today", "system", "about", "music"]` | live |
| `desktops.mode` | string (`"canvas"` or `"fixed"`) | `"canvas"` | live |
| `desktops.active_radius` | f64 | `900.0` | live |
| `desktops.snap_back` | bool (`fixed` only) | `false` | live |
| `desktops.idle_ms` | u64 | `800` | live |
| `desktops.show` | string (`"dots"`, `"icons"`, `"count"`) | `"dots"` | live |
| `desktops.max_title_chars` | usize | `40` | live |
| `desktops.items[].name` | string | `""` | live |
| `desktops.items[].label` | string | `""` | live |
| `desktops.items[].x` | f64 | `0.0` | live |
| `desktops.items[].y` | f64 | `0.0` | live |
| `desktops.items[].zoom` | f64 | `1.0` | live |
| `modules.weather.provider` | string (`"open-meteo"` only) | `"open-meteo"` | live |
| `modules.weather.latitude` | f64 | `51.2465` | live |
| `modules.weather.longitude` | f64 | `22.5684` | live |
| `modules.weather.units` | string (`"metric"` or `"imperial"`) | `"metric"` | live |
| `modules.music.lyrics` | bool | `true` | live |
| `modules.music.lyrics_provider` | string (`"lrclib"` only) | `"lrclib"` | live |
| `modules.music.lyrics_offset_ms` | i64 | `0` | live |
| `modules.tray.mode` | string (`"auto"`, `"force"`, `"off"`) | `"auto"` | live |
| `modules.tray.max_items` | usize | `8` | live |
| `modules.audio.step` | u8 (percent per wheel click) | `5` | live |
| `modules.power.confirm` | array of strings | `["reboot", "shutdown"]` | live |
| `appearance.colors.palette` | string (palette name or `"dynamic"`) | `"gray"` | live |
| `appearance.colors.wallpaper` | string (wallpaper path, `dynamic` only) | `""` | live |
| `appearance.fonts.size_percent` | u32 (80–140) | `100` | live |
| `appearance.fonts.emphasized_headings` | bool | `false` | live |
| `appearance.fonts.rounded_letters` | bool | `false` | live |
| `appearance.fonts.titles` | string | `"Inter"` | live |
| `appearance.fonts.text` | string | `"Inter"` | live |
| `appearance.fonts.descriptions` | string | `"Inter"` | live |
| `appearance.fonts.numbers` | string | `"Inter"` | live |
| `appearance.fonts.monospace` | string | `"JetBrainsMono Nerd Font"` | live |
| `appearance.fonts.icons` | string | `"JetBrainsMono Nerd Font"` | live |
| `appearance.shapes.shape` | string | `"flower"` | live |
| `appearance.shapes.corners` | f32 (0.5–2.0) | `1.0` | live |
| `appearance.components.icons_in_switches` | bool | `true` | live |
| `appearance.components.slider_thickness` | f32 (0.5–2.0) | `0.9` | live |
| `appearance.components.wavy_progress` | bool | `true` | live |
| `appearance.components.progress_thickness` | u32 (1–12) | `4` | live |
| `appearance.cursors.size` | u32 (16–48) | `24` | live |
| `appearance.cursors.theme` | string | `""` | live |
| `appearance.windows.border` | u32 (0–8) | `0` | live |
| `appearance.windows.corner_radius` | u32 (0–32) | `16` | live |
| `appearance.windows.shadows` | bool | `true` | live |
| `appearance.windows.shadow_thickness` | u32 (0–32) | `12` | live |
| `appearance.windows.shadow_intensity` | i32 (0–100) | `60` | live |
| `appearance.windows.shell_shadows` | bool | `true` | live |
| `appearance.windows.shell_bar` | bool | `false` | live |
| `appearance.windows.shell_panels` | bool | `true` | live |
| `appearance.windows.shell_widgets` | bool | `true` | live |
| `appearance.windows.shell_notifications` | bool | `true` | live |
| `appearance.windows.shell_thickness` | u32 (0–32) | `18` | live |
| `appearance.windows.shell_intensity` | i32 (0–100) | `45` | live |
| `terminal.shell` | string (`"fish"`, `"zsh"`, `"bash"`) | `"fish"` | live |
| `terminal.fastfetch.enabled` | bool | `true` | live |
| `terminal.fastfetch.logo` | string (`"distro"`, `"cookie"`, `"none"`) | `"cookie"` | live |
| `terminal.fastfetch.info` | string (`"everything"`, `"main"`, `"little"`) | `"main"` | live |
| `terminal.fastfetch.labels` | string (`"words"`, `"icons"`) | `"icons"` | live |
| `terminal.fastfetch.theme_colors` | bool | `true` | live |

An unknown tab name in `island.tabs` is skipped with a warning. `modules.tray.mode = "auto"` does not draw icons when the StatusNotifier watcher belongs to another bar (e.g. waybar); `"force"` hosts them anyway.

Example:

```toml
[bar]
height = 36
margin = 8
accent = "#8ab4ff"

[island]
tabs = ["today", "system", "about", "music"]

[modules.weather]
latitude = 52.2297
longitude = 21.0122

[desktops]
mode = "canvas"

[[desktops.items]]
name = "main"
label = "1"
x = 0.0
y = 0.0
zoom = 1.0
```

## Blur

The shell reports blur regions through `ext-background-effect-v1`; this needs no driftwm config changes. If the compositor does not expose the protocol, the window-rule fallback works. Details, snippet and verification: [`docs/driftwm-blur.md`](docs/driftwm-blur.md).

## Control

```sh
cookieshell msg desktop next        # switch desktop (next, prev, name, 1..N)
cookieshell msg toggle-island       # open/close the panel
cookieshell msg toggle-island system  # open a specific tab
cookieshell msg reload              # reload the config
cookieshell msg quit                # quit the shell
```

With no running shell, `msg` exits with code 3.

## Settings

The separate `cookieshell-settings` app (the second binary in this repo) edits `config.toml` in a normal xdg window. The shell does not launch it — `install.sh` adds the shortcut to the driftwm config. Manually:

```toml
[keybindings]
"mod+s" = "spawn /home/your-user/.local/bin/cookieshell-settings"
```

If the `[keybindings]` section already exists, add only the `"mod+s"` line with the absolute path to `cookieshell-settings`. Section and key names depend on the driftwm version — check them before pasting.

The app writes **the same** file the shell reads: atomically (temp + rename) 400 ms after the last change. `config.toml.bak` is created on the first save in a session, only when it does not exist yet, and is never overwritten — the hand-written original survives. The shell reloads changes live. Comments in `config.toml` are **not preserved** when the app saves — after the first save the file contains only known keys.

Pages:

- **Home** — theme, shell state (running/not running, version, desktop count), shortcuts and a tip.
- **Appearance**:
  - **Themes** — 40 fixed palettes plus `dynamic`, an accent computed from the wallpaper set in `[appearance.colors] wallpaper`.
  - **Fonts** — `fc-list` families for titles, text, descriptions, numbers, monospace and icons; a global 80–140% scale. `rounded_letters` currently applies to the settings app only.
  - **Shapes** — 36 shapes for the avatar, weather icon and music artwork, plus a 0.5–2.0 corner multiplier.
  - **Components** — icons in switches, slider thickness and wavy progress. `icons_in_switches` currently applies to the settings app only.
  - **Cursors** — a theme from `~/.icons`, `~/.local/share/icons` and `/usr/share/icons`, plus a 16–48 size. The value is written to `~/.config/cookieshell/env`; the shell reads it once at startup and passes the variables only to processes it spawns. No rc block sources that file, so the change affects new apps launched by the shell; the compositor cursor needs a relogin only if you also export those variables in your session. `unset` only skips a variable — an inherited value stays.
  - **Windows** — border, radius and shadows of CookieShell windows plus shadows of its surfaces. By default the panel, menu, cards and collapsed island use a 16 px radius and a 0 px border from `[appearance.windows]`; `bar.radius` acts as an override (it changes only the desktop pills in the bar, not the panel pills), and `island.radius` is ignored. `shell_bar` has no effect (the bar sits on the screen edge), and `shell_notifications` has none either — the shell has no notification surface. Other apps' frames are drawn by driftwm.
- **Desktop**:
  - **Terminal** — shell (fish/zsh/bash), a preview from real `hostinfo` and a Fastfetch preset (logo, info scope, labels, theme colors). Generates `~/.config/fastfetch/config.jsonc` and appends a marked block to the selected shell's rc.
  - **Infinity Desktop** — canvas/fixed mode, snap back, active radius, idle and the desktop list.
- **Wallpaper** — coming soon (the rail item is inactive).

## Keybindings

The shell does not grab global shortcuts. Switching desktops and toggling the panel are bound in driftwm:

```toml
[keybindings]
"mod+1" = "spawn cookieshell msg desktop 1"
"mod+2" = "spawn cookieshell msg desktop 2"
"mod+Tab" = "spawn cookieshell msg desktop next"
"mod+space" = "spawn cookieshell msg toggle-island"
```

Section and key names depend on the driftwm version — check your version's documentation before pasting. The examples assume `cookieshell` is on `PATH`; otherwise use the absolute path (for example `/home/your-user/.local/bin/cookieshell`).

Note: driftwm binds `mod+1..4` to bookmarks by default. CookieShell does not override them — change the bindings yourself if you want them to switch desktops.

Settings (`SUPER+S`) launch `cookieshell-settings`; see [Settings](#settings).

## Troubleshooting

```sh
cookieshell doctor
```

Prints a checklist: runtime directory, driftwm socket and `state` reply, config, blur rule, presence of `wpctl` and `checkupdates`. `ok` / `warn` / `fail`; exit code 1 only on `fail`.

```sh
cookieshell doctor --perf
```

Adds two measurement lines: `perf rss` from `VmRSS` in `/proc/self/status` and `perf cpu` — the CPU-time delta over 5 s. A missing `/proc` field prints `unavailable` and does not change the exit code.

Common cases:

- **The bar does not appear** — no `wlr-layer-shell` in the compositor or a wrong `bar.output`; check `doctor` and the shell log.
- **Empty tray** — the StatusNotifier watcher is owned by another bar; `doctor` shows the reason, `modules.tray.mode = "force"` hosts them anyway.
- **No weather** — no network or wrong `latitude`/`longitude`; the HTTP error is logged and the label simply disappears.
- **No lyrics** — LRCLIB has no synced lyrics for the track; the panel shows `No synced lyrics` rather than an empty area.
- **Config does not apply** — a TOML typo keeps the old config and logs a parse error; fix the file and save again (or `cookieshell msg reload`).

## Performance budget

- Idle RSS: target < 150 MB.
- Idle CPU: no redraw without animation; clock 1 s, audio 1 s, battery 30 s.
- Idle GPU: target < 3%.

RSS and CPU are measured by `cookieshell doctor --perf`. GPU is not measured by the shell — there is no portable counter. Check manually with `nvtop` (AMD/Intel) or `radeontop` (AMD) on a static bar.

## Documentation

- [`docs/driftwm-blur.md`](docs/driftwm-blur.md) — blur: protocol, fallback, verification.
- [`docs/superpowers/specs/2026-12-11-cookieshell-design.md`](docs/superpowers/specs/2026-12-11-cookieshell-design.md) — design.
