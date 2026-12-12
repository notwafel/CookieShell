# CookieShell — design

Date: 2026-12-11
Status: draft for acceptance
Author: jointly (operator + agent)

## 1. Intent

CookieShell is a bar + panel for the **driftwm** compositor, written in Rust, without Quickshell and without QML. It should reproduce the look of the reference (transparent + blur, dynamic island, consistent tray), use little RAM and GPU, and be fully driven by a configuration file.

Why: the current shell in the reference (DarkShadowShell, Hyprland + Quickshell) eats 0.5–2 GB RAM and ~15% GPU. CookieShell should look the same at a cost of roughly 100–150 MB RAM and a few percent GPU.

## 2. Goals

- Bar in three zones: left (logo, desktops, active window title), center (dynamic island), right (power, wifi, bluetooth, audio, tray).
- Dynamic island: collapsed it shows the date, time, weather, volume; a click expands a panel with Today / System / About / Music tabs.
- Smooth animations for opening, tab switching and lyrics mode.
- Tray through StatusNotifierItem with our own icon and menu rendering (not the app's native menu).
- Music through MPRIS; synced lyrics from LRCLIB.
- Everything configurable in TOML, hot reload.
- Transparency and blur: the compositor does the blur (driftwm window rule), not the shell.
- No crash when a service is missing (MPRIS, NM, BlueZ, tray, network).

## 3. Non-goals (v1)

- Settings GUI (next year).
- Our own driftwm fork.
- Real, hidden workspaces. driftwm has one canvas; a "desktop" is a region of the canvas.
- Notification daemon, launcher, lock screen, wallpaper daemon.
- Joining a new Wi-Fi network and pairing new BT devices (v1 only status, toggle, known networks/devices; full dialogs in M5+).
- Quickshell, QML, GTK, Electron.

## 4. Anti-goals

- >200 MB RSS at idle.
- >5% GPU at idle on a static bar.
- Visible animation stutter.
- A change that requires recompilation.
- A crash or an empty bar when one D-Bus service is down.
- Blur drawn by a shell-side shader.

## 5. Constraints

- driftwm: smithay, one canvas, bookmarks, IPC over a Unix socket (`driftwm msg`, `subscribe`).
- `wlr-layer-shell` supported. Layer surfaces can get `blur = true` from a window rule (confirmed in `src/render/layers.rs`).
- driftwm supports `ext-background-effect-v1` (the client declares its own blur region), and `iced_exwlshell` exposes `BlurRegions`. This is the preferred path because it needs no compositor config edits.
- Global `[decorations] blur` does **not** cover layer surfaces; a per-rule or per-client region is required.
- The compositor exposes no "show only windows from region X" API. All windows are always on the canvas.
- One StatusNotifier watcher per session, but many hosts. If the watcher belongs to waybar, `auto` does not draw the tray (to avoid duplicate icons); `force` hosts it anyway.
- System: Arch Linux, Wayland, PipeWire, NetworkManager, BlueZ.

## 6. Considered approaches

### A. Bookmarks as desktops (chosen)

The shell keeps desktop definitions in its own config. Switching = `Camera` + optional `Zoom`. The active desktop = the nearest one to the camera. Busy = has a window assigned (nearest desktop to the window position). Zero compositor changes.

Cost: small. Minus: windows of other desktops are still on the canvas and visible while panning. "Fixed mode" can only restore the camera; it cannot block gestures.

### B. Fork driftwm

Real canvases and hidden windows. Rejected: maintaining an experimental fork of an AI-made compositor means every bug is ours and every upstream commit is a conflict.

### C. Move windows off-screen / suspend

Rejected: breaks alt-tab, session restore and app state.

## 7. Stack

- Language: Rust 2024, MSRV matching iced 0.14.
- UI: `iced` 0.14 + `iced_exwlshell` 0.21 (layer-shell, multiple surfaces, popups are treated as experimental and unused).
- Renderer: wgpu.
- D-Bus: `zbus` (MPRIS, NetworkManager, BlueZ, SNI, DBusMenu, logind).
- Async: tokio (iced feature).
- Serialization: `serde`, `serde_json`, `toml`.
- HTTP: `reqwest` with rustls (LRCLIB, Open-Meteo).
- Images: `image` (album art, tray icons).
- Icons: built-in SVG (Lucide, ISC) + `iced` svg feature.
- Fonts: system through `fontdb`, built-in fallback.
- Logs: `tracing` + `tracing-subscriber`.
- Config hot reload: `notify` + 250 ms debounce.
- Tests: `cargo test`, `clippy -D warnings`, `rustfmt`.

## 8. Process architecture

One binary crate `cookieshell`, modules:

```
src/
  main.rs            # start iced, CLI
  app.rs             # UI state, Message, update, view
  config.rs          # schema, load, merge, watch
  theme.rs           # colors, typography, spacing, radius
  ipc/
    mod.rs           # serde types for driftwm
    client.rs        # socket, request/reply
    subscribe.rs     # state stream into an iced Subscription
    control.rs       # our own CLI socket (desktop next, toggle-island)
  desktop.rs         # desktop model, window assignment, active
  surfaces/
    bar.rs           # left zone, collapsed island, right zone
    panel.rs         # expanded panel, tabs
    menu.rs          # tray menu
    scrim.rs         # click outside the panel
  widgets/           # shared: pill, icon_button, slider, ring, card
  tabs/
    today.rs
    system.rs
    about.rs
    music.rs
    lyrics.rs
  services/
    mpris.rs
    lyrics.rs
    weather.rs
    audio.rs
    network.rs
    bluetooth.rs
    power.rs
    battery.rs
    sysinfo.rs
    tray/
      mod.rs         # SNI watcher + items
      dbusmenu.rs    # layout and events
      icon.rs        # pixmap -> iced image
  util/              # truncate, easing, spring, lrc parser
```

Rules:

- The UI is single-threaded (iced). All services communicate through `Message` and `Subscription`. No `Arc<Mutex<...>>` in UI state.
- Every service has its own state type and its own error; a missing service = `Unavailable` state, not a panic.
- No `unwrap()` in runtime paths outside invariants proven by the type.

## 9. Wayland surfaces

Four independent layer surfaces, all with the `cookieshell-*` namespace:

| Namespace | Layer | Anchor | Size | Role |
|---|---|---|---|---|
| `cookieshell-bar` | Top | top, left, right | full width × `bar.height` | bar + collapsed island |
| `cookieshell-panel` | Overlay | top, center | `island.width_expanded` × tab height | expanded panel |
| `cookieshell-menu` | Overlay | top, right | 280 × dynamic | tray menu |
| `cookieshell-scrim` | Top | top, left, right, bottom | full screen minus the bar | close on click |

- `cookieshell-bar` has a `bar.height` surface and `exclusive_zone = bar.height`; the compositor adds `margin` to the zone, so exactly `height + margin` is reserved and windows start at the bar's bottom edge.
- The panel and menu start hidden; they are shown by `iced_exwlshell` (open/close surface), not by changing the transparency of the whole screen.
- The scrim appears together with the panel/menu, anchored with a top margin equal to the bar height. A click on the scrim closes the panel.
- `Escape` closes the panel: the panel is created with `Exclusive` keyboard interactivity while open (`OnDemand` would only focus it after a click, so Escape would not work immediately). The scrim blocks clicks into windows anyway, so the panel is modal.
- xdg popups are not used (experimental in iced_exwlshell).

**Output.** v1 draws all surfaces on one output: `[bar] output = "auto" | "<name>"`. `auto` takes the output under the cursor at startup (fallback: the first active one). The panel, menu and scrim are on the same output as the bar. `cookieshell msg desktop ...` acts on that output. Multi-output (a bar on every screen, per-output active desktop, panel on the clicked screen) is M7; the state architecture keeps data per output from the start, but v1 renders one.

## 10. Blur and transparency

The shell draws a semi-transparent background (`#1c1c1ecc` etc.). driftwm provides the blur, in two ways:

1. **Preferred: client region.** `iced_exwlshell` exposes `BlurRegions`; the shell declares pill/panel rectangles through `ext-background-effect-v1`. Zero user configuration, blur exactly where needed.
2. **Fallback: window rule.** If the region does not work (older driftwm), `doctor` prints a snippet for `~/.config/driftwm/config.toml`:

```toml
[[window_rules]]
app_id = "cookieshell-bar"
blur   = true

[[window_rules]]
app_id = "cookieshell-panel"
blur   = true

[[window_rules]]
app_id = "cookieshell-menu"
blur   = true
```

Without either path the shell still works, only the background is flat. `doctor` distinguishes "no protocol" from "no rule".

`corner_radius` and `shadow` on layer surfaces are opt-in; we do not rely on them. iced draws the rounding, the shadow stays inside the surface (padding).

## 11. Desktop model

Config:

```toml
[desktops]
mode = "canvas"        # "canvas" | "fixed"
active_radius = 900    # canvas units
snap_back = false      # fixed only: return to the active one after idle
idle_ms = 800
show = "dots"          # "dots" | "icons" | "count"
max_title_chars = 40

[[desktops.items]]
name  = "main"
label = "1"
x     = 0
y     = 0
zoom  = 1.0
```

- **Source of truth**: the CookieShell config. We neither read nor write driftwm bookmarks. That leaves one place with positions and zoom, and the user's existing bookmarks stay untouched.
- **Switch**: send `{"Camera":[x,y]}` and, if `zoom` is set, `{"Zoom":zoom}`. The shell ignores its own feedback for 500 ms to avoid flicker.
- **Active**: the desktop with the minimum Euclidean distance from the output's `camera`. If the distance > `active_radius`, the last active one stays (hysteresis). Computed per output, even though v1 renders one.
- **Busy**: a window is assigned to the nearest desktop by `position`. Excluded: `is_widget`, `suspended`, and entries from the top-level `pinned` and `fullscreen` arrays (matched by `id`). Baseline: driftwm `main` from 2026-12-11; `windows[]` has `id, app_id, title, position, size, is_focused, is_widget, suspended, mode, pid`, and pinned/fullscreen live in separate arrays.
- **Counter**: `count` = number of assigned windows. `dots` = dots (max 3). `icons` = `app_id` icons (max 4).
- **Active window title**: `is_focused` from the feed, truncated to `max_title_chars` with an ellipsis.
- **Fixed mode**: additionally `snap_back` after `idle_ms` without camera changes, if outside `active_radius`. Gestures stay active; this is a deliberate limitation, not a block.
- **No desktops in the config**: the shell behaves like a plain bar without the desktop zone.
- **Keys**: the shell neither grabs nor overrides driftwm's `mod+1..4` (they still go to bookmarks). Switching desktops is `cookieshell msg desktop ...`; the user binds it themselves if they want. `doctor` detects the collision and shows a ready snippet.

## 12. Data sources

| Data | Source | Frequency |
|---|---|---|
| Windows, camera, zoom, focus | driftwm `subscribe` (JSON line) | per event, throttled to 30 Hz |
| Desktops | our own config | hot reload |
| MPRIS | zbus, `org.mpris.MediaPlayer2.*` | signals + position every 500 ms while playing |
| Lyrics | LRCLIB HTTP, LRC cache | once per track |
| Weather | Open-Meteo HTTP | 15 min |
| Volume/microphone | `wpctl` (get/set), poll 1 s, debounce 40 ms | 1 s |
| Wi-Fi | NetworkManager D-Bus | signals + 5 s |
| Bluetooth | BlueZ D-Bus | signals |
| Battery | `/sys/class/power_supply` | 30 s |
| CPU/RAM/disk/temp | `/proc`, `/sys` | 2 s (only while the panel is open) |
| Power | logind/systemctl | on action |
| Tray | SNI + DBusMenu through zbus | signals |

driftwm subscription: the parser ignores unknown fields (`#[serde(default)]`), throttles to 30 Hz and does not trigger a redraw when the snapshot did not change. Contract: driftwm `main` from 2026-12-11. The version is recorded in the README and checked in `doctor`; a missing field is never a parse error.

Fullscreen: if `outputs.<bar_output>.fullscreen` is not empty, the bar hides (`[bar] hide_on_fullscreen = true`, default) and the panel does not open. After leaving fullscreen the bar returns.

## 13. Dynamic island — look and behavior

### Collapsed (in the bar)

A pill in the center: icon/logo, date `Fri · 11/12`, time `18:59`, weather `0°` + icon, volume bars. Width animated with a spring. Click = open panel. Right click = quick menu (play/pause, mute).

### Expanded

A panel below the bar, same gradient/glass, 24 px rounding. Top row: four pill tabs with an icon and label; the active tab has a lighter background and a subtle glow. Tab transition: content crossfade 180 ms + 8 px shift; the panel height changes abruptly on tab change (surface resize), the content animates inside.

#### Today

Left column: weekday, large date, weather (icon, temperature, description, city). Right: month + calendar grid, today highlighted. Bottom: day progress bar with a percentage. Everything on a transparent background, no dark card.

#### System

Designed from scratch, consistent with the rest:

- Top row: three large cards: CPU (ring %), RAM (ring %), Disk (ring %).
- Middle: network (SSID, IP, ↓/↑), battery (%, time), temperature.
- Bottom: shortcuts: mute microphone, power-saving mode, refresh, open `btop`/`nm-connection-editor`.

No historical charts in v1 (current values only).

#### About

Hostname, distribution, kernel, driftwm version, CookieShell version, uptime, session. A large system icon/logo. The info card is transparent, not dark. "Updates" section: if `checkupdates` is available, show the count; the button opens a terminal with `sudo pacman -Syu`. No updater of our own.

#### Music

Artwork on the left (rounded), title, artist, album. A progress bar with time. Prev/play/next buttons. The top-right `Lyrics` button toggles lyrics mode. **No** sound waves under the title.

#### Lyrics

The panel grows to ~720 × 220. Three lines: previous (dimmed), current (larger, brighter, subtle glow), next (dimmed). Scrolling with a spring, timing from MPRIS position + the config offset. No synced lyrics = a "No synced lyrics" message, not an empty area. Source: LRCLIB, cache in `~/.cache/cookieshell/lyrics/<sha256>.lrc`.

## 14. Right zone

Order: power, wifi, bluetooth, volume, tray.

- **Power**: a click opens a menu: Lock, Logout, Suspend, Reboot, Shutdown. Confirmation only for Reboot/Shutdown (click again within 3 s).
- **Wi-Fi**: icon depends on signal strength; a click opens the network list (SSID, strength, security), radio toggle, "Open network settings" (`nm-connection-editor`). Joining a new network in v1 goes through the system editor.
- **Bluetooth**: status + list of known devices, connect/disconnect, adapter toggle. Pairing new devices in v1 goes through `bluetoothctl` in a terminal (button).
- **Volume**: a click opens the sink slider + mute, the microphone slider + mute. Scrolling on the icon changes the volume.
- **Tray**: SNI icons, max `modules.tray.max_items`; the excess goes into an "overflow" menu. Left click = Activate, middle = SecondaryActivate, right = our own menu.

**SNI roles.** Watcher (`org.kde.StatusNotifierWatcher`) and host are two roles. `[modules.tray] mode`:

- `"auto"` (default): if the watcher name is free, CookieShell takes it and is the host. If the watcher belongs to someone else (waybar), the tray is hidden and `doctor` says why — no duplicate icons.
- `"force"`: registers as a host next to a foreign watcher. Deliberate duplicates, for testing or when another host does not draw icons.
- `"off"`: no tray.

CookieShell is always the host of its own items; it does not render icons from a foreign host.

### Tray menu (our own)

Rendered from DBusMenu: header (icon, name, "Running in the background" status), items, separators, and a destructive action at the bottom (if the item exposes Quit/Close) in the `danger` color. Hover = lighter background. Click = `Event(id, "clicked")`. `AboutToShow` is called before opening. No menu = right click does Activate.

## 15. Configuration

File: `~/.config/cookieshell/config.toml` (respects `XDG_CONFIG_HOME`). A missing file = built-in defaults. Hot reload, a parse error does not kill the process: the last good config stays + a log toast.

Skeleton:

```toml
[bar]
output = "auto"
hide_on_fullscreen = true
height = 36
margin = 8
padding = 12
radius = 18
font = "Inter"
font_size = 13
background = "#1c1c1ecc"
foreground = "#f5f5f7"
muted = "#a1a1a6"
accent = "#8ab4ff"
border = "#ffffff1a"

[island]
width_collapsed = 320
width_expanded = 640
radius = 22
show_weather = true
show_volume = true
tabs = ["today", "system", "about", "music"]

[modules.weather]
provider = "open-meteo"
latitude = 51.2465
longitude = 22.5684
units = "metric"

[modules.music]
lyrics = true
lyrics_provider = "lrclib"
lyrics_offset_ms = 0

[modules.tray]
mode = "auto"
max_items = 8

[modules.audio]
step = 5

[modules.power]
confirm = ["reboot", "shutdown"]
```

Every section is optional. Unknown keys = a warning, not an error.

**Hot reload.** Live: colors, transparency, module visibility, desktop list, weather coordinates, lyrics offset, `max_title_chars`, `tray.mode`. Requires a restart: `bar.height`, `bar.output`, `bar.font`, `bar.font_size`, `island.width_*`. After a change that requires a restart the shell prints a clear message in the log and in `doctor`; it does not try to recreate surfaces on the fly. This is a deliberate trade-off: fewer intermediate states and bugs.

## 16. Our own IPC (CLI)

A separate socket `$XDG_RUNTIME_DIR/cookieshell.sock`, 0600, JSON line:

```
cookieshell msg desktop <name|next|prev|1..N>
cookieshell msg toggle-island [today|system|about|music|lyrics]
cookieshell msg reload
cookieshell msg doctor
```

For binding in driftwm:

```toml
[keybindings]
"mod+1" = "spawn cookieshell msg desktop 1"
"mod+2" = "spawn cookieshell msg desktop 2"
"mod+Tab" = "spawn cookieshell msg desktop next"
```

Note: `mod+1..4` in driftwm go to bookmarks by default. The shell does not override them; if the user wants them to switch desktops, they change the bindings themselves (snippet above). `doctor` detects the collision.

`doctor` checks: the driftwm socket, driftwm version, blur rules / blur protocol, MPRIS, NM, BlueZ, SNI watcher/host, fonts, LRCLIB, output, key collisions.

## 17. Performance

- Idle: no animation = no redraw. Clock tick 1 s, audio poll 1 s, battery 30 s.
- Panel open: system stats 2 s, MPRIS position 500 ms only while `Playing`.
- Animations: spring, 60 FPS, only during a transition; stop once stable.
- driftwm feed: throttled to 30 Hz, identical snapshots skipped.
- Cache: artwork and lyrics on disk; weather in memory.
- Budget: RSS < 150 MB idle, GPU < 3% idle. Measured in `doctor --perf`.

## 18. Milestones

| # | Scope | Acceptance criterion |
|---|---|---|
| M0 | Scaffold, config, theme, logs, driftwm IPC, state model, empty surfaces | `cargo run` shows a transparent bar; `subscribe` updates the state; config and parser tests |
| M1 | Left zone: logo, desktops, occupancy, title, switching + CLI | Clicking a desktop changes the camera; active/busy matches the feed; assignment tests |
| M2 | Collapsed island + panel + Today/System/About + animations + scrim/Escape | Open/close without flicker; tab switching; Escape and an outside click close it |
| M3 | Right zone: power, audio, wifi/bt status, battery | The power menu works; scrolling changes the volume; a missing service = a hidden icon, not a crash |
| M4 | Music + MPRIS + lyrics + lyrics mode | Metadata and player control; lines match the position; cache |
| M5 | Tray SNI + DBusMenu + our own menu | Icons visible; right click renders the menu in our style; actions work |
| M6 | Polish: hot reload, doctor, README, perf, integration tests | Budgets met; `doctor` green; installation docs |
| M7 | Multi-output: a bar on every screen, per-output active desktop, panel on the clicked screen | Two monitors: independent desktops and panels; no flicker between screens |

Snowflake rule: every milestone ends with a green `cargo test`, `clippy`, `fmt` and a manual test in nested driftwm (`driftwm --backend winit`).

## 19. Tests

- Unit: config parse/merge/defaults, truncate, spring, LRC parser, lyrics line selection, window-to-desktop assignment, active desktop with hysteresis, MPRIS metadata mapping.
- Integration: a fake driftwm socket serving snapshots; fake MPRIS through zbus (optional); model tests without UI.
- Manual: nested driftwm + shell; scenarios: no socket, no MPRIS, no NM, no tray, watcher busy, config change (live and restart), fullscreen, 100 windows, pan/zoom with the panel open.
- No pixel tests in v1.

## 20. Risks

| Risk | Mitigation |
|---|---|
| iced_exwlshell is a young API, changes between versions | pin the version, an abstraction over surfaces, no popups |
| driftwm is experimental, IPC will change | tolerant parser, `doctor` detects the version |
| Blur: protocol unsupported or no rule | the client declares the region; fallback rule + `doctor` + snippet |
| SNI watcher taken by another bar | `auto` hides the tray and says why; `force` deliberately duplicates |
| Per-frame feed during pan/zoom | 30 Hz throttle + diff |
| System fonts | fontdb + built-in fallback |
| Album art / lyrics HTTP | timeout, cache, graceful empty state |
| `mod+1..4` collision with driftwm bookmarks | the shell does not override; `doctor` shows a snippet and warns |

## 21. Decisions left to the builder

- Exact spring and easing constants.
- Icon selection (Lucide) and its map for app_id.
- Micro-layout of the System cards.
- Whether `icons` in desktops shows app icons or only dots (default: dots).
- Lyrics cache format (raw LRC vs parsed JSON).
- How tray menu positions are computed (deterministic from the config width).
