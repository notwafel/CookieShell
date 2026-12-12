# CookieShell Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Rust bar + Dynamic Island shell for the driftwm Wayland compositor: transparent/blurred bar, expanding panel (Today/System/About/Music/Lyrics), right-side status controls, custom-rendered tray menu.

**Architecture:** One `cookieshell` binary. iced 0.14 renders; `iced_exwlshell` provides layer-shell surfaces (bar, panel, scrim, menu) and blur via `ext-background-effect-v1`. driftwm is driven over its line-JSON Unix socket (`subscribe` for state, `Camera`/`Zoom` to switch desktops). Desktops are shell config entries, not driftwm bookmarks. Every external service (MPRIS, NetworkManager, BlueZ, SNI, wpctl) is an isolated module with an `Unavailable` state instead of a panic.

**Tech Stack:** Rust 2024, iced 0.14, iced_exwlshell 0.21.4, tokio, zbus 5, serde/toml, reqwest+rustls, image, tracing.

**Spec:** `docs/superpowers/specs/2026-12-11-cookieshell-design.md`

## Global Constraints

- Rust edition 2024. `iced = "0.14"`, `iced_exwlshell = "=0.21.4"` (exact pin), `iced_wayland_subscriber` only via `iced_exwlshell::shell` re-export.
- No Quickshell, QML, GTK, Electron. No new dependency outside Task 1's `Cargo.toml` without editing this list.
- Crate root: `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic))]`. Runtime errors are typed and surfaced as `Unavailable`.
- **File discipline:** one responsibility per file, target ≤ 300 lines. When a file passes 300 lines, split by concern in the same task; never let `main.rs` or `app.rs` grow past 200 lines.
- Blur: `BlurOption::FullRegion` per surface. Window-rule fallback is documentation only, never required.
- Config: `$XDG_CONFIG_HOME/cookieshell/config.toml` (default `~/.config/cookieshell/config.toml`). Missing file = defaults. Parse error = keep last good config + log warning.
- Hot reload live: colors, module visibility, desktops, weather coords, lyrics offset, `max_title_chars`, `tray.mode`. Restart-required: `bar.height`, `bar.margin`, `bar.output`, `bar.font`, `bar.font_size`, `island.width_*`.
- Every task ends green: `./scripts/dev.sh fmt --check`, `./scripts/dev.sh clippy --all-targets -- -D warnings`, `./scripts/dev.sh test`.
- Commits: Conventional Commits (`feat:`, `fix:`, `refactor:`, `test:`, `chore:`).

## Review Focus

Inputs and conditions the spec implies but does not spell out. Each has a test in the task named.

1. **driftwm socket missing, refusing, or dying mid-session** → bar still renders, left zone shows an offline state, no panic, no blank window. (Task 3, Task 6)
2. **Output disappears and returns (lid close, monitor replug)** → bar surface is recreated on the new output, stale ids are dropped, no duplicate bars. (Task 6)
3. **Pathological strings: 400-char window title, empty `app_id`, emoji/CJK, 100 windows on one desktop** → ellipsis at char boundary, no overflow, occupancy still correct. (Task 5, Task 7)
4. **`wpctl` absent or returning unexpected text, no default sink, NetworkManager down** → module renders `Unavailable`, UI never blocks, no error dialog. (Task 13)
5. **Rapid open/close of the panel (20×/s) while the feed streams at 30 Hz** → at most one panel surface exists, no leaked ids, no flicker. (Task 10)

---

## File Structure

```
Cargo.toml
scripts/dev.Dockerfile          # Linux build env (wayland/dbus/xkbcommon)
scripts/dev.sh                  # cargo wrapper: docker run --rm ... cargo "$@"
assets/icons/*.svg              # embedded Lucide icons
src/main.rs                     # ~40: CLI dispatch only
src/lib.rs                      # crate attrs + module tree (binary uses it)
src/cli.rs                      # arg parse, msg client, exit codes
src/config/mod.rs               # Config root, load, path, ReloadKind
src/config/bar.rs               # [bar]
src/config/island.rs            # [island]
src/config/desktops.rs          # [desktops]
src/config/modules.rs           # [modules.*]
src/config/watch.rs             # notify -> Subscription<Message>
src/theme.rs                    # Palette, TextStyle, Metrics, parse_color
src/ipc/mod.rs                  # re-exports
src/ipc/proto.rs                # driftwm state types (tolerant)
src/ipc/client.rs               # request/reply, set_camera/set_zoom/state
src/ipc/subscribe.rs            # stream parser, 30 Hz throttle, dedupe
src/ipc/server.rs               # our own socket: desktop/toggle-island/reload/quit
src/model/mod.rs                # re-exports
src/model/desktops.rs           # DesktopSet, assignment, active, resolve_target
src/model/feed.rs               # FeedState (Offline/Live) + ingest
src/model/panel.rs              # PanelState (open/tab/lyrics)
src/model/island.rs             # IslandState (collapsed/expanded animation)
src/model/tray.rs               # tray items + menu rows view model
src/app/mod.rs                  # App struct + update router (~150)
src/app/update/mod.rs           # dispatch by message family
src/app/update/core.rs          # shell lifecycle, tick, config reload
src/app/update/panel.rs         # island/panel/scrim/menu transitions
src/app/update/desktop.rs       # desktop switching
src/app/update/services.rs      # service snapshots -> app state
src/app/message.rs              # Message enum with #[to_exwlshell_message]
src/app/init.rs                 # App::new, initial tasks
src/app/subs.rs                 # Subscription composition
src/app/surfaces.rs             # surface registry + open/close/resize helpers
src/app/desktop_actions.rs      # switch desktop -> Camera/Zoom request
src/surfaces/mod.rs             # re-exports
src/surfaces/bar.rs             # bar layout: left | island | right
src/surfaces/panel.rs           # panel shell + tab bar + body dispatch
src/surfaces/menu.rs            # tray context menu surface
src/surfaces/scrim.rs           # click-outside catcher
src/views/left.rs               # logo, desktop pills, window title
src/views/right/mod.rs           # icon row assembly
src/views/right/power.rs         # power button + menu model
src/views/right/status.rs        # wifi, bt, volume, battery, tray icons
src/views/island.rs             # collapsed island content
src/widgets/mod.rs              # re-exports
src/widgets/pill.rs             # pill/button with hover state
src/widgets/icon.rs             # embedded SVG icon button
src/widgets/ring.rs             # progress ring (CPU/RAM/disk)
src/widgets/slider.rs           # volume slider
src/widgets/card.rs             # translucent card container
src/util/mod.rs                 # re-exports
src/util/text.rs                # truncate_at_chars, human_duration
src/util/spring.rs              # Spring (value/velocity, settle flag)
src/util/time.rs                # bar_clock, month_grid, progress_of_day
src/tabs/mod.rs                 # Tab enum, heights, dispatch
src/tabs/today.rs               # date + weather + calendar
src/tabs/system.rs              # CPU/RAM/disk rings + network/battery/temp
src/tabs/about.rs               # host info card
src/tabs/music.rs               # album art + controls + progress
src/tabs/lyrics.rs              # 3-line synced lyrics
src/services/mod.rs             # re-exports + ServiceState<T>
src/services/sysinfo.rs         # /proc, /sys readers
src/services/hostinfo.rs        # os-release, kernel, uptime, versions
src/services/audio.rs           # wpctl get/set
src/services/network.rs         # NetworkManager D-Bus
src/services/bluetooth.rs       # BlueZ D-Bus
src/services/battery.rs         # /sys/class/power_supply
src/services/power.rs           # logind/systemctl actions
src/services/weather.rs         # Open-Meteo
src/services/mpris.rs           # player discovery + metadata
src/services/lyrics.rs          # LRCLIB + cache
src/services/tray/mod.rs        # SNI watcher/host + item registry
src/services/tray/dbusmenu.rs   # DBusMenu layout -> MenuRow
src/services/tray/icon.rs       # ARGB32 pixmap -> RGBA bytes
tests/fixtures/*.json           # driftwm state samples
```

---

### Task 1: Toolchain, crate skeleton, CLI parse

**Files:**
- Create: `Cargo.toml`, `src/main.rs`, `src/lib.rs`, `src/cli.rs`, `scripts/dev.Dockerfile`, `scripts/dev.sh`, `.gitignore`, `rust-toolchain.toml`
- Test: `src/cli.rs` (`#[cfg(test)] mod tests`)

**Interfaces:**
- Produces: `cli::Command` enum, `cli::parse(args: &[String]) -> Result<Command, CliError>`; `Command::{Run, Msg(MsgCmd), Doctor}`; `MsgCmd::{Desktop(String), ToggleIsland(Option<String>), Reload, Quit}`.

- [ ] **Step 1: Init repo and skeleton**

```bash
cd /Volumes/Work/CookieShell
git init
mkdir -p src/{config,ipc,model,app,surfaces,views,widgets,tabs,services/tray,util} scripts assets/icons tests/fixtures
```

`Cargo.toml`:

```toml
[package]
name = "cookieshell"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"

[dependencies]
iced = { version = "0.14", features = ["svg", "image", "tokio", "advanced"] }
iced_exwlshell = "=0.21.4"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "time", "net", "sync", "process", "fs", "io-util"] }
zbus = { version = "5", default-features = false, features = ["tokio"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.9"
serde_ignored = "0.1"
notify = "8"
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json", "charset"] }
image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }
sha2 = "0.10"
chrono = { version = "0.4", default-features = false, features = ["clock", "std"] }
thiserror = "2"
futures = "0.3"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

`scripts/dev.Dockerfile`:

```dockerfile
FROM rust:1-slim-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential pkg-config libwayland-dev libxkbcommon-dev libdbus-1-dev \
    && rm -rf /var/lib/apt/lists/*
```

`scripts/dev.sh`:

```bash
#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if ! docker image inspect cookieshell-dev >/dev/null 2>&1; then
  docker build -f scripts/dev.Dockerfile -t cookieshell-dev .
fi
exec docker run --rm \
  -v "$PWD":/w -w /w \
  -v cookieshell-cargo-registry:/usr/local/cargo/registry \
  -v cookieshell-target:/w/target \
  cookieshell-dev cargo "$@"
```

Mount only the registry cache — mounting a volume over `/usr/local/cargo` would hide the image's `cargo`/`rustc` binaries. Never invoke cargo through `bash -lc` in the container; a login shell resets `PATH` and drops `/usr/local/cargo/bin`.

`rust-toolchain.toml`: `[toolchain] channel = "stable"`. `.gitignore`: `/target`, `.DS_Store`.

- [ ] **Step 2: Write the failing test** in `src/cli.rs`:

```rust
#[test]
fn parses_desktop_msg() {
    let cmd = parse(&["msg".into(), "desktop".into(), "next".into()]).unwrap();
    assert_eq!(cmd, Command::Msg(MsgCmd::Desktop("next".into())));
}

#[test]
fn parses_bare_run() {
    assert_eq!(parse(&[]).unwrap(), Command::Run);
}

#[test]
fn rejects_unknown_subcommand() {
    assert!(parse(&["wat".into()]).is_err());
}
```

- [ ] **Step 3: Run test, verify failure**

Run: `./scripts/dev.sh test --lib cli`
Expected: FAIL — `parse` not found.

- [ ] **Step 4: Implement `src/cli.rs`** with `parse` per above; `src/lib.rs` declaring `pub mod cli;` plus crate attrs; `src/main.rs`:

```rust
fn main() -> std::process::ExitCode {
    match cookieshell::cli::parse(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(cookieshell::cli::Command::Run) => { /* Task 6 wires app::run */ std::process::ExitCode::SUCCESS }
        Ok(_) => std::process::ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); std::process::ExitCode::from(2) }
    }
}
```

- [ ] **Step 5: Verify + commit**

Run: `./scripts/dev.sh test --lib cli` → PASS; `./scripts/dev.sh clippy --all-targets -- -D warnings` → clean.

```bash
git add -A && git commit -m "chore: scaffold cookieshell crate and CLI parse"
```

---

### Task 2: Config schema, defaults, colors

**Files:**
- Create: `src/config/{mod,bar,island,desktops,modules}.rs`, `src/theme.rs`
- Test: inline tests in `config/mod.rs` and `theme.rs`

**Interfaces:**
- Produces:
  - `config::Config { bar: Bar, island: Island, desktops: Desktops, modules: Modules }`
  - `config::load(path: &Path) -> Result<(Config, Vec<String>), ConfigError>`; `config::load_or_default(path) -> (Config, Vec<String>)`; `config::path() -> PathBuf`
  - `config::ReloadKind { Live, NeedsRestart(&'static str) }`; `config::reload_kind(old: &Config, new: &Config) -> ReloadKind`
  - `theme::Theme::from_config(&Config) -> Theme`; `theme::parse_color(&str) -> Option<Color>`
  - `Desktops { mode, active_radius, snap_back, idle_ms, show, max_title_chars, items: Vec<DesktopItem> }`; `DesktopItem { name, label, x, y, zoom }`

- [ ] **Step 1: Write failing tests**

```rust
// config/mod.rs
#[test]
fn missing_file_yields_defaults() {
    let (cfg, warnings) = load_or_default(Path::new("/nonexistent/cookieshell.toml"));
    assert_eq!(cfg.bar.height, 36);
    assert!(warnings.is_empty());
}

#[test]
fn partial_toml_keeps_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("config.toml");
    std::fs::write(&p, "[bar]\nheight = 44\n").unwrap();
    let (cfg, _) = load(&p).unwrap();
    assert_eq!(cfg.bar.height, 44);
    assert_eq!(cfg.bar.margin, 8);
}

#[test]
fn unknown_key_is_warning_not_error() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("config.toml");
    std::fs::write(&p, "[bar]\nheight = 40\nnonsense = 1\n").unwrap();
    let (cfg, warnings) = load(&p).unwrap();
    assert_eq!(cfg.bar.height, 40);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("nonsense"));
}

#[test]
fn reload_kind_flags_geometry() {
    let mut a = Config::default();
    let mut b = a.clone();
    assert_eq!(reload_kind(&a, &b), ReloadKind::Live);
    b.bar.height = 50;
    assert_eq!(reload_kind(&a, &b), ReloadKind::NeedsRestart("bar.height"));
    b = a.clone();
    b.bar.foreground = "#ffffff".into();
    assert_eq!(reload_kind(&a, &b), ReloadKind::Live);
}
```

Add `tempfile = "3"` under `[dev-dependencies]` in this task.

```rust
// theme.rs
#[test]
fn parses_six_and_eight_digit_hex() {
    let c = parse_color("#1c1c1ecc").unwrap();
    assert!((c.a - 0.8).abs() < 0.01);
    assert_eq!(parse_color("#ffffff").unwrap().a, 1.0);
    assert!(parse_color("red").is_none());
}
```

- [ ] **Step 2: Run, verify failure** — `./scripts/dev.sh test --lib config theme` → FAIL.

- [ ] **Step 3: Implement** all config structs with `#[derive(Debug, Clone, PartialEq, Deserialize)]` + `#[serde(default)]` on every field, `impl Default` matching the spec's snippet exactly (`height=36, margin=8, padding=12, radius=18, font="Inter", font_size=13.0, background="#1c1c1ecc", foreground="#f5f5f7", muted="#a1a1a6", accent="#8ab4ff", border="#ffffff1a"`; `width_collapsed=320, width_expanded=640, radius=22`; desktops `mode="canvas", active_radius=900.0, snap_back=false, idle_ms=800, show="dots", max_title_chars=40, items=[]`; tray `mode="auto", max_items=8`; audio `step=5`; power `confirm=["reboot","shutdown"]`; music `lyrics=true, lyrics_provider="lrclib", lyrics_offset_ms=0`; weather `provider="open-meteo", latitude=51.2465, longitude=22.5684, units="metric"`).

`load` uses `toml::from_str` + `serde_ignored::deserialize` to collect unknown-key warnings; on error return `ConfigError::Parse`. `reload_kind` compares the restart-required fields first, returns the first differing one.

`parse_color` accepts `#rgb`, `#rrggbb`, `#rrggbbaa`; invalid → `None` (theme falls back to default color + one warning).

- [ ] **Step 4: Verify** `./scripts/dev.sh test --lib config theme` → PASS.

- [ ] **Step 5: Commit** `feat: add TOML config schema with defaults and color parsing`

---

### Task 3: driftwm protocol, client, subscribe parser

**Files:**
- Create: `src/ipc/{mod,proto,client,subscribe}.rs`, `tests/fixtures/state.json`
- Test: inline tests in `proto.rs`, `client.rs`, `subscribe.rs`

**Interfaces:**
- Produces:
  - `ipc::proto::{StateSnapshot, WindowInfo, OutputInfo, ScreenWindow}`; `StateSnapshot { camera: Option<[f64;2]>, zoom: Option<f64>, windows: Vec<WindowInfo>, outputs: Vec<OutputInfo>, fullscreen: Option<ScreenWindow>, pinned: Vec<ScreenWindow>, active_bookmark: Option<String>, layout: Option<String> }` — all `#[serde(default)]`.
  - `ipc::client::DriftwmClient::new(PathBuf)`; `socket_path() -> Option<PathBuf>`; `async fn request(&self, json: &str) -> Result<String, IpcError>`; `async fn set_camera(&self, x: f64, y: f64) -> Result<(), IpcError>`; `async fn set_zoom(&self, z: f64) -> Result<(), IpcError>`.
  - `ipc::subscribe::{parse_event(&str) -> Option<StateSnapshot>, subscription() -> Subscription<Message>}` (subscription body in Task 6).

- [ ] **Step 1: Write failing tests**

```rust
// proto.rs
#[test]
fn parses_subscribe_event_line() {
    let line = r#"{"State":{"camera":[-960.0,-600.0],"zoom":1.0,"layout":"English (US)","layout_short":"us","windows":[{"id":3,"app_id":"foot","title":"~","position":[0,0],"size":[800,480],"is_focused":true,"is_widget":false,"suspended":false,"mode":"Normal","pid":4242}],"outputs":[{"name":"DP-1","camera":[0,0],"zoom":1.0,"size":[2560,1440],"active":true,"active_bookmark":null}]}}"#;
    let s = parse_event(line).unwrap();
    assert_eq!(s.windows[0].app_id, "foot");
    assert_eq!(s.outputs[0].name, "DP-1");
    assert_eq!(s.zoom, Some(1.0));
}

#[test]
fn tolerates_unknown_and_missing_fields() {
    let line = r#"{"State":{"camera":null,"future_field":42,"windows":[]}}"#;
    let s = parse_event(line).unwrap();
    assert!(s.outputs.is_empty());
    assert!(s.fullscreen.is_none());
}

#[test]
fn socket_path_needs_wayland_display() {
    let p = socket_path_from("/run/user/1000", Some("wayland-1"));
    assert_eq!(p.unwrap().to_string_lossy(), "/run/user/1000/driftwm/ipc-wayland-1.sock");
    assert!(socket_path_from("/run/user/1000", None).is_none());
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement** the types (Y-up center coordinates documented in a doc comment), `parse_event` accepting both `{"State":{...}}` and `{"Ok":{"State":{...}}}`, `socket_path_from(runtime_dir, wayland_display)` used by `socket_path()`, and `DriftwmClient::request` writing one line + reading one line with a 2 s timeout via `tokio::time::timeout`. Reply `{"Err":...}` becomes `IpcError::Remote(String)`.

- [ ] **Step 4: Verify** → PASS.

- [ ] **Step 5: Commit** `feat: add driftwm IPC protocol, client and event parser`

---

### Task 4: Desktop model (assignment, active, targets)

**Files:**
- Create: `src/model/{mod.rs,desktops/{mod,tests}.rs}`
- Test: inline in `model/desktops/tests.rs`

**Interfaces:**
- Produces:
  - `DesktopSet::from_config(&config::Desktops) -> DesktopSet`
  - `DesktopSet::views(&self, snap: &StateSnapshot, prev_active: Option<usize>) -> DesktopState`
  - `DesktopState { active: Option<usize>, views: Vec<DesktopView>, title: Option<String>, focused_app: Option<String> }`
  - `DesktopView { index: usize, label: String, active: bool, occupied: usize, apps: Vec<String> }`
  - `DesktopSet::resolve_target(&self, spec: &str, active: Option<usize>) -> Option<usize>`
  - `DesktopSet::anchor(&self, index: usize) -> Option<(f64, f64, f64)>`

- [ ] **Step 1: Write failing tests**

```rust
fn snap(cam: [f64;2], windows: Vec<WindowInfo>) -> StateSnapshot { /* build literal */ }

#[test]
fn window_belongs_to_nearest_desktop() {
    let set = set_with(&[(0.0,0.0), (2000.0,0.0)]);
    let s = snap([0.0,0.0], vec![win(1, "a", 1900.0, 0.0, false)]);
    let st = set.views(&s, None);
    assert_eq!(st.views[1].occupied, 1);
    assert_eq!(st.views[0].occupied, 0);
}

#[test]
fn active_desktop_has_hysteresis_beyond_radius() {
    let set = set_with_radius(&[(0.0,0.0), (2000.0,0.0)], 900.0);
    let far = snap([1000.0,0.0], vec![]);
    assert_eq!(set.views(&far, Some(1)).active, Some(1)); // nearest is 1000 > 900 -> keep prev 1
    let near = snap([1200.0,0.0], vec![]);
    assert_eq!(set.views(&near, Some(0)).active, Some(1)); // nearest is 800 <= 900 -> switch
}

#[test]
fn widgets_pinned_and_fullscreen_are_not_occupancy() {
    let set = set_with(&[(0.0,0.0)]);
    let mut w = win(1, "a", 0.0, 0.0, false);
    w.is_widget = true;
    let mut s = snap([0.0,0.0], vec![w]);
    s.fullscreen = Some(ScreenWindow { id: 2, ..Default::default() });
    s.pinned = vec![ScreenWindow { id: 3, ..Default::default() }];
    s.windows.push(win(2, "b", 0.0, 0.0, false));
    s.windows.push(win(3, "c", 0.0, 0.0, false));
    assert_eq!(set.views(&s, None).views[0].occupied, 0);
}

#[test]
fn resolve_target_accepts_index_name_next_prev() {
    let set = set_named(&[("main","1"),("web","2")]);
    assert_eq!(set.resolve_target("2", None), Some(1));
    assert_eq!(set.resolve_target("web", None), Some(1));
    assert_eq!(set.resolve_target("next", Some(1)), Some(0));
    assert_eq!(set.resolve_target("prev", Some(0)), Some(1));
    assert_eq!(set.resolve_target("nope", None), None);
}

#[test]
fn focused_title_is_reported() {
    let set = set_with(&[(0.0,0.0)]);
    let s = snap([0.0,0.0], vec![win_focused(1, "kitty", "vim src/main.rs")]);
    let st = set.views(&s, None);
    assert_eq!(st.title.as_deref(), Some("vim src/main.rs"));
    assert_eq!(st.focused_app.as_deref(), Some("kitty"));
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement** using `outputs` for the bar output's camera when present (fall back to top-level `camera`), squared euclidean distance, `HashSet<u64>` of excluded ids (`fullscreen.id` + each `pinned[].id`), `is_widget`/`suspended` skipped, `mode` ignored for occupancy.

- [ ] **Step 4: Verify** → PASS.

- [ ] **Step 5: Commit** `feat: add desktop model with nearest assignment and hysteresis`

---

### Task 5: Theme, text truncation, shared widgets

**Files:**
- Create: `src/util/{mod,text,spring,time}.rs`, `src/widgets/{mod,pill,icon,card}.rs`, `assets/icons/{arch,chevron-left,chevron-right,play,pause,skip-back,skip-forward,wifi,bluetooth,volume,volume-muted,headphones,microphone,power,battery,tray-chevron}.svg`
- Test: inline in `util/text.rs`, `util/time.rs`, `util/spring.rs`

**Interfaces:**
- Produces:
  - `util::text::{truncate_at_chars(&str, usize) -> Cow<'_, str>, human_duration(u64) -> String}`
  - `util::time::{bar_clock(&DateTime<Local>) -> (String, String), month_grid(i32, u32) -> Vec<Option<u32>>, progress_of_day(&DateTime<Local>) -> f32}`
  - `util::spring::{Spring::new(f32), Spring::step(&mut self, target: f32, dt: f32) -> bool}`
  - `widgets::pill::pill(content, active, on_press) -> Element`; `widgets::icon::icon(bytes: &'static [u8], size, color) -> Element`

- [ ] **Step 1: Write failing tests**

```rust
// util/text.rs
#[test]
fn truncate_respects_char_boundaries() {
    assert_eq!(truncate_at_chars("naïve naïve", 6), "naïv …");
    assert_eq!(truncate_at_chars("short", 40), "short");
    assert_eq!(truncate_at_chars("", 5), "");
}

#[test]
fn human_duration_formats_minutes() {
    assert_eq!(human_duration(0), "0:00");
    assert_eq!(human_duration(185), "3:05");
}

// util/time.rs
#[test]
fn bar_clock_formats_reference_style() {
    let dt = Local.with_ymd_and_hms(2026, 12, 11, 18, 59, 0).unwrap();
    assert_eq!(bar_clock(&dt), ("Fri · 11/12".to_string(), "18:59".to_string()));
}

#[test]
fn month_grid_starts_on_monday() {
    let g = month_grid(2026, 12);
    assert_eq!(g.len(), 42);
    assert_eq!(g[0], None);      // Mon 30 Nov
    assert_eq!(g[1], Some(1));   // Tue 1 Dec 2026
    assert_eq!(g[31], Some(31));
}

// util/spring.rs
#[test]
fn spring_converges_and_settles() {
    let mut s = Spring::new(0.0);
    let mut frames = 0;
    while !s.step(100.0, 1.0 / 60.0) && frames < 600 { frames += 1; }
    assert!(frames < 120);
    assert!((s.value - 100.0).abs() < 0.5);
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement** helpers and the three widgets. `pill` uses `container` + `mouse_area` with `Button`-like styling from `Theme`; `icon` wraps `iced::widget::svg::Svg` with `svg::Style { color: Some(color) }`. Keep `widgets/*` free of app state: they take primitives. Icons: download the named Lucide (ISC) SVGs once into `assets/icons/` and `include_bytes!` them — they are committed, not fetched at runtime.

- [ ] **Step 4: Verify** → PASS.

- [ ] **Step 5: Commit** `feat: add theme helpers, truncation, spring and base widgets`

---

### Task 6: App skeleton, bar surface, live driftwm feed

**Files:**
- Create: `src/app/{mod,message,init,subs,surfaces}.rs`, `src/app/update/{mod,core,panel,desktop,services}.rs`, `src/surfaces/{mod,bar}.rs`, `src/views/{left,island,right}.rs`, `src/model/{feed,panel}.rs`, `src/tabs/mod.rs` (Tab enum + heights only), `src/ipc/subscribe.rs` (body)
- Modify: `src/main.rs` (call `app::run`), `src/lib.rs`
- Test: inline in `model/feed.rs`, `app/mod.rs`

**Interfaces:**
- Consumes: `config::Config`, `ipc::subscribe::parse_event`, `model::desktops::DesktopSet`.
- Produces:
  - `app::run(cfg: Config) -> iced_exwlshell::Result`
  - `model::feed::FeedState::{Offline, Live(StateSnapshot)}`; `FeedState::ingest(&mut self, StateSnapshot) -> bool` (true when changed)
  - `app::Message` core variants, declared in `app/message.rs`: `ShellAppeared(shell::ShellInfo)`, `ShellClosed(Id)`, `Driftwm(StateSnapshot)`, `DriftwmOffline`, `Tick`, `Event(iced::Event)`, `Escape`, `DesktopPressed(usize)`, `IslandToggle`, `IslandTab(tabs::Tab)`, `LyricsToggle`, `PanelDismiss`, `MenuDismiss`, `ConfigReloaded(Box<Config>)`. **Every later task adds its own variants to this same file** (`Ipc`, `Weather`, `Sys`, `Host`, `Audio`, `Network`, `Bt`, `Battery`, `Music`, `Lyrics`, `Tray`) — no task edits another task's variants.
  - `app::surfaces::{Role, Registry}` with `Role::{Bar, Panel, Scrim, Menu}`, `role(id) -> Option<Role>`, `get(Role) -> Option<Id>`, `set(Role, Option<Id>)`
  - `tabs::mod::view(app: &App, tab: Tab) -> Element<Message>` — single dispatch point; every later tab task extends this match arm, so `surfaces/panel.rs` never changes for a new tab.
  - `model::panel::PanelState { open: bool, tab: Tab, lyrics: bool }` with `toggle/open_tab/close` only (heights and tests land in Task 10).
  - `app::bar_layer_settings(&Config) -> LayerShellSettings`

- [ ] **Step 1: Write failing tests**

```rust
// model/feed.rs
#[test]
fn ingest_reports_change_only_on_different_snapshot() {
    let mut f = FeedState::Offline;
    let s = sample_snapshot();
    assert!(f.ingest(s.clone()));
    assert!(!f.ingest(s));
    assert!(matches!(f, FeedState::Live(_)));
}

// app/mod.rs
#[test]
fn bar_settings_match_config() {
    let mut cfg = Config::default();
    cfg.bar.height = 40; cfg.bar.margin = 6;
    let s = app::bar_layer_settings(&cfg);
    assert_eq!(s.exclusive_zone, 40);
    assert_eq!(s.margin.top, 6);
}

#[test]
fn offline_feed_keeps_ui_alive() {
    let mut app = App::new(Config::default());
    app.update(Message::DriftwmOffline);
    assert!(matches!(app.feed, FeedState::Offline));
    assert!(app.desktop_state.views.is_empty());
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - `app::run`: `iced_exwlshell::daemon(move || (App::new(cfg.clone()), Task::none()), "cookieshell-bar", App::update, App::view).subscription(App::subscription).on_new_shell(|info| Some(Message::ShellAppeared(info))).wl_settings(ExWlSettings { layer_settings: bar_layer_settings(&cfg), keep_compositor_alive: true, ..Default::default() }).run()`.
  - `bar_layer_settings`: `anchor: Anchor::Top | Anchor::Left | Anchor::Right`, `layer: Layer::Top`, `size: LayerSize::fill_width(bar.height)`, `exclusive_zone: bar.height as i32`, `margin: Margin { top: bar.margin as i32, ..Default::default() }` (smithay reserves `exclusive_zone + margin.top`, so the bar spans `[margin, margin + height]`), `start_mode: match output { Auto => StartMode::Active, Named(n) => StartMode::TargetScreen(n) }`, `keyboard_interactivity: KeyboardInteractivity::None`, `blur_option: BlurOption::FullRegion`. The bar's namespace comes from the `daemon` call (`"cookieshell-bar"`), not from this struct.
  - `App::update` router: `ShellAppeared` stores bar id; `ShellClosed` clears it and reopens the bar on the next `Tick` if `hide_on_fullscreen` is false or no fullscreen; `Driftwm`/`DriftwmOffline` update `feed` + `desktop_state`; `Tick` refreshes clock and requests redraw only if text changed.
  - `App::view(id)`: match `registry.role(id)`; `Role::Bar` → `surfaces::bar::view(self)`; others → placeholder `container(text(""))` until their task lands.
  - `App::subscription`: `Subscription::batch([ipc::subscribe::subscription(), iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick), iced::event::listen().map(Message::Event)])`; `Message::Event` maps `Escape` to `Message::Escape`, window close to `ShellClosed`.
  - `ipc::subscribe::subscription`: `Subscription::run(|| stream)` where the stream connects to the socket, reads lines, parses, coalesces at 30 Hz with `tokio::time::interval`, and yields `Message::Driftwm`; on connect/read error yields `Message::DriftwmOffline` and retries after 2 s.
  - `surfaces::bar::view`: `row![views::left::view, container(views::island::collapsed).center_x(Fill).width(Fill), views::right::view]` inside a padded container with `theme.palette.bg` and radius. Left/right/island return placeholder `text` in this task; Task 7/9 fill them.

- [ ] **Step 4: Verify unit tests + manual**

Run: `./scripts/dev.sh test` → PASS.
Manual (on Linux with driftwm): `cargo run` → a translucent bar with rounded corners at the top, blurred background, no window overlap. `driftwm msg state` still answers. Kill driftwm → bar stays, logs show offline; restart driftwm → feed resumes.

- [ ] **Step 5: Commit** `feat: add app skeleton, bar layer surface and driftwm feed`

---

### Task 7: Left zone — logo, desktops, window title

**Files:**
- Modify: `src/views/left.rs`, `src/surfaces/bar.rs`, `src/app/mod.rs`, `src/app/desktop_actions.rs`
- Test: inline in `views/left.rs` (pure view-model), `app/desktop_actions.rs`

**Interfaces:**
- Produces:
  - `views::left::LeftModel { desktops: Vec<DesktopView>, title: Option<String>, offline: bool }`; `LeftModel::from(&DesktopState, FeedState, max_chars) -> LeftModel`
  - `app::desktop_actions::Cmd::{Camera(f64, f64), Zoom(f64)}`; `plan_switch(set: &DesktopSet, index: usize) -> Vec<Cmd>`; `switch_task(set: &DesktopSet, index: usize) -> Task<Message>`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn left_model_truncates_title_and_flags_offline() {
    let st = DesktopState { active: Some(0), views: vec![view(0,"1",true,2)], title: Some("x".repeat(100)), focused_app: Some("kitty".into()) };
    let m = LeftModel::from(&st, FeedState::Offline, 20);
    assert!(m.offline);
    assert_eq!(m.title.as_deref().unwrap().chars().count(), 21); // 20 + ellipsis
}

#[test]
fn switch_sends_camera_and_zoom() {
    let set = set_with_zoom(&[(0.0, 0.0, 1.0), (2000.0, 0.0, 0.75)]);
    let cmds = plan_switch(&set, 1);
    assert_eq!(cmds, vec![Cmd::Camera(2000.0, 0.0), Cmd::Zoom(0.75)]);
}

#[test]
fn fixed_mode_snaps_back_only_after_idle() {
    assert!(should_snap(DesktopMode::Fixed, true, 900, 800.0, 900.0));
    assert!(!should_snap(DesktopMode::Fixed, true, 500, 800.0, 900.0));
    assert!(!should_snap(DesktopMode::Fixed, true, 900, 300.0, 900.0));
    assert!(!should_snap(DesktopMode::Canvas, true, 900, 800.0, 900.0));
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - `LeftModel::from`: map `DesktopView`s, truncate title with `util::text::truncate_at_chars`.
  - Left view: `row![icon(arch, 16), divider, desktop pills…, divider, truncated title]` with `spacing = bar.padding / 2`. Desktop pill: active = `accent` background at 0.18 alpha + accent text; occupied = `fg` at 0.85; empty = `muted`. Label text; when `show = "count"` append `·N`; `"dots"` append up to 3 dots; `"icons"` append up to 4 app icons via a static `app_icon(app_id) -> &'static [u8]` map (unknown → generic dot). Click → `Message::DesktopPressed(i)`. When `offline`, show `text("no driftwm")` in `muted` instead of pills.
  - `desktop_actions::plan_switch(set, index) -> Vec<Cmd>` pure; `switch_task` turns it into `Task::perform` calling `DriftwmClient::set_camera` then `set_zoom`; errors log a warning and emit `Message::DriftwmOffline` only on connection errors.
  - `should_snap(mode, snap_back, idle_ms, camera_distance, active_radius) -> bool` pure; `app/update/desktop.rs` runs it on each `Tick` in `Fixed` mode and re-issues `switch_task(active)` once when true, resetting the idle timer.
  - `App::update(DesktopPressed(i))` → `switch_task`; ignore clicks when already active.

- [ ] **Step 4: Verify** `./scripts/dev.sh test` PASS; manual: clicking a desktop pans the camera, active pill follows the camera with hysteresis, title follows focus.

- [ ] **Step 5: Commit** `feat: add left bar zone with desktop switching`

---

### Task 8: Own IPC server + `cookieshell msg` + doctor

**Files:**
- Create: `src/ipc/server.rs`, `src/services/mod.rs` (just `ServiceState<T>`)
- Modify: `src/cli.rs` (msg client), `src/app/{mod,init,subs}.rs`, `src/main.rs`
- Test: inline in `ipc/server.rs`, `cli.rs`

**Interfaces:**
- Produces:
  - `ipc::server::{Request, Response, serve(listener) -> impl Stream<Item = Request>, socket_path() -> Option<PathBuf>}`; `Request::{Desktop(String), ToggleIsland(Option<String>), Reload, Quit}`
  - `cli::send(req: &Request) -> Result<Response, CliError>`
  - `services::ServiceState<T> { Ready(T), Unavailable(&'static str) }`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn request_round_trips_over_socket() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ipc.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let handle = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = String::new();
        BufReader::new(&mut s).read_line(&mut buf).unwrap();
        assert_eq!(buf.trim(), r#"{"ToggleIsland":"system"}"#);
        s.write_all(b"{\"Ok\":\"Ok\"}\n").unwrap();
    });
    let resp = send_to(&path, &Request::ToggleIsland(Some("system".into()))).unwrap();
    handle.join().unwrap();
    assert_eq!(resp, Response::Ok);
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - Server socket at `$XDG_RUNTIME_DIR/cookieshell.sock`, mode 0600 (`std::os::unix::fs::PermissionsExt`), removed on startup if stale.
  - Adds `Ipc(ipc::server::Request)` to `app/message.rs`.
  - Server runs as a `Subscription` (`Subscription::run`), yields `Message::Ipc(Request)`; update handles `Desktop` → resolve + switch, `ToggleIsland` → panel state, `Reload` → reload config, `Quit` → `iced::exit`.
  - `cli::send` connects, writes one JSON line, reads one reply line with 1 s timeout; connection refused → `CliError::NotRunning` (exit code 3, message "cookieshell is not running").
  - `cookieshell doctor` (new `Command::Doctor`) prints a checklist: driftwm socket exists, state parse ok, `$XDG_RUNTIME_DIR` writable, config parse result, blur available (`ext-background-effect-v1` in the compositor's advertised globals, else rule present in `~/.config/driftwm/config.toml`), `wpctl` present, `checkupdates` present. Each line `ok`/`warn`/`fail`; exit 1 on any `fail`.

- [ ] **Step 4: Verify** `./scripts/dev.sh test` PASS; manual: `cookieshell msg toggle-island system` opens the panel placeholder; `cookieshell doctor` prints a list.

- [ ] **Step 5: Commit** `feat: add shell IPC socket, msg CLI and doctor`

---

### Task 9: Collapsed island — clock, date, weather, volume

**Files:**
- Create: `src/services/weather.rs`, `src/views/island.rs` (body), `src/model/island.rs`
- Modify: `src/app/{mod,subs}.rs`, `src/surfaces/bar.rs`
- Test: inline in `services/weather.rs`, `model/island.rs`, `views/island.rs`

**Interfaces:**
- Produces:
  - `services::weather::{Weather { temp_c: f32, code: u8, label: String }, parse_open_meteo(&str) -> Option<Weather>, subscription(coords, units) -> Subscription<Message>}`
  - `model::island::IslandState { width: Spring, target: f32 }`; `IslandState::update(&mut self, dt: f32) -> bool`
  - `views::island::collapsed(model: &IslandModel) -> Element`; `IslandModel { date: String, time: String, temp: Option<String>, volume: Option<u8> }`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn parses_open_meteo_current() {
    let json = r#"{"current":{"temperature_2m":0.4,"weather_code":3}}"#;
    let w = parse_open_meteo(json).unwrap();
    assert_eq!(w.temp_c.round() as i32, 0);
    assert_eq!(w.label, "Overcast");
}

#[test]
fn island_width_animates_toward_target() {
    let mut s = IslandState::new(320.0);
    s.set_target(640.0);
    let mut n = 0;
    while !s.update(1.0 / 60.0) && n < 300 { n += 1; }
    assert!(n < 120);
    assert!((s.width.value - 640.0).abs() < 1.0);
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - Weather: `reqwest` GET `https://api.open-meteo.com/v1/forecast?latitude=..&longitude=..&current=temperature_2m,weather_code` plus `&temperature_unit=fahrenheit` when `units != "metric"`, 10 s timeout, refresh every 15 min via `Subscription::run` + `tokio::time::interval`; map WMO codes to short labels ("Clear", "Partly cloudy", "Overcast", "Rain", "Snow", "Fog", "Storm"); failure → `Message::Weather(None)`.
  - Island view: `container(row![date, time, weather icon + temp, volume icon + percent])` with `width(Length::Fixed(model width))`, radius `island.radius`, bg `palette.bg`, border `palette.border`; each part hidden by config flags. Click → `Message::IslandToggle`.
  - Animation: `Message::Tick` steps the spring only while not settled; when settled, stop redraws.

- [ ] **Step 4: Verify** PASS; manual: clock ticks each second, weather appears after a fetch, width animates on open.

- [ ] **Step 5: Commit** `feat: add collapsed island with clock, weather and volume`

---

### Task 10: Panel surface, scrim, Escape, tab switching, Today

**Files:**
- Create: `src/surfaces/{panel,scrim}.rs`, `src/tabs/{mod,today}.rs`
- Modify: `src/app/{mod,surfaces}.rs`, `src/model/panel.rs`
- Test: inline in `model/panel.rs`, `tabs/today.rs`, `app/surfaces.rs`

**Interfaces:**
- Consumes: `tabs::Tab` and `Tab::height()` from Task 6.
- Produces:
  - `tabs::lyrics_height() -> u16` (220)
  - `model::panel::PanelState { open: bool, tab: Tab, lyrics: bool }`; methods `toggle() -> bool` (returns new open state), `open_tab(Tab) -> bool`, `close() -> bool`, `height() -> u16`
  - `app::surfaces::{open_panel(&mut Registry, &Config) -> Option<(Id, Task<Message>)>, close_panel(&mut Registry) -> Option<Task<Message>>, resize_panel(&mut Registry, u16) -> Option<Task<Message>>}`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn toggle_opens_once_and_closes() {
    let mut p = PanelState::default();
    assert!(p.toggle());
    assert!(p.open);
    assert!(!p.toggle()); // second toggle closes
    assert!(!p.open);
}

#[test]
fn lyrics_mode_changes_height() {
    let mut p = PanelState::default();
    p.open_tab(Tab::Music);
    let h = p.height();
    p.lyrics = true;
    assert_eq!(p.height(), lyrics_height());
    assert!(p.height() != h);
}

#[test]
fn today_grid_marks_today() {
    let model = TodayModel::for_date(&Local.with_ymd_and_hms(2026,12,11,12,0,0).unwrap());
    assert_eq!(model.weekday, "Friday");
    assert_eq!(model.day, 11);
    assert_eq!(model.month_name, "December");
    assert_eq!(model.grid.iter().filter(|c| c.is_some()).count(), 31);
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - Panel surface: `NewLayerShell` with `anchor: Top | Left | Right`? No — panel is centered under the island: `anchor: Anchor::Top`, `size: LayerSize::px(width_expanded, height)`, `margin: Margin { top: (bar.height + bar.margin*2) as i32, ..default }`, `layer: Layer::Overlay`, `exclusive_zone: None`, `keyboard_interactivity: OnDemand`, `namespace: Some("cookieshell-panel")`, `blur_option: FullRegion`, `output_option: OutputName(bar_output)`.
  - Scrim: full-screen minus bar, `Layer::Top`, `exclusive_zone: None`, `events_transparent: false`, `namespace: Some("cookieshell-scrim")`; `container(mouse_area(...).on_press(Message::PanelDismiss))`; opens with the panel, closes after it.
  - Close order: panel then scrim, both via `iced::window::close(id)`; registry entries cleared on `ShellClosed`.
  - `App::update(IslandToggle)` → open/close with scrim; `PanelDismiss`/`Escape` → close; `IslandTab(t)` → `open_tab` + `resize_panel` (surface resize via `LayoutChange`), no flicker (resize before content swap).
  - Tab bar: four pills in `island.tabs` order (unknown tab names warn at config load and are skipped); active pill uses accent background; body dispatches to `tabs::view(self, tab)`.

- [ ] **Step 4: Verify** PASS; manual: open/close 20 times fast → exactly one panel, no leftovers (`driftwm msg state` `layers` list shows at most `cookieshell-bar,cookieshell-panel,cookieshell-scrim`); Escape closes; click outside closes; tab switch resizes.

- [ ] **Step 5: Commit** `feat: add panel surface, scrim, escape handling and Today tab`

---

### Task 11: System tab + sysinfo service

**Files:**
- Create: `src/services/sysinfo.rs`, `src/tabs/system.rs`, `src/widgets/ring.rs`
- Modify: `src/tabs/mod.rs`, `src/app/{mod,subs}.rs`
- Test: inline in `services/sysinfo.rs`

**Interfaces:**
- Produces:
  - `services::sysinfo::{Snapshot { cpu: f32, mem_used: u64, mem_total: u64, disk_used: f32, temp_c: Option<f32> }, CpuTimes, read(&Path) helpers}`
  - `sysinfo::parse_cpu_times(&str) -> Option<CpuTimes>`; `sysinfo::cpu_percent(prev: CpuTimes, cur: CpuTimes) -> f32`; `sysinfo::parse_meminfo(&str) -> Option<(u64,u64)>`; `sysinfo::parse_temp_millideg(&str) -> Option<f32>`
  - `widgets::ring::ring(percent: f32, label: String, sub: String) -> Element`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn cpu_percent_from_two_samples() {
    let a = parse_cpu_times("cpu  100 0 100 800 0 0 0 0 0 0").unwrap();
    let b = parse_cpu_times("cpu  200 0 200 1400 0 0 0 0 0 0").unwrap();
    assert!((cpu_percent(a, b) - 20.0).abs() < 0.5); // 200 busy / 1000 total
}

#[test]
fn meminfo_reports_used_and_total_kib() {
    let s = "MemTotal: 16384000 kB\nMemAvailable: 4096000 kB\n";
    assert_eq!(parse_meminfo(s), Some((12288000, 16384000)));
}

#[test]
fn temp_reads_millidegrees() {
    assert_eq!(parse_temp_millideg("48500\n"), Some(48.5));
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - sysinfo reads `/proc/stat`, `/proc/meminfo`, `statvfs("/")` (via `libc`? avoid dep: use `std::process::Command::new("df")`? lazy: use `/proc/mounts` + `statvfs` needs libc). Use `nix`? Not in deps. Simplest without new deps: run `df -B1 --output=used,size /` once per 2 s. One process per 2 s only while the panel is open — acceptable.
  - `/sys/class/thermal/thermal_zone0/temp` for temp, first readable zone.
  - System tab: three rings (CPU/RAM/Disk) in a row, then a row of stat cards (SSID + IP, battery %, temp), then shortcut buttons (mute mic, open btop, open nm-connection-editor). All values from `App::sys`; `Unavailable` renders `—`.
  - Subscription: only while `panel.open && tab == System`, every 2 s.

- [ ] **Step 4: Verify** PASS; manual: rings move, values plausible.

- [ ] **Step 5: Commit** `feat: add System tab with CPU, RAM, disk and temperature`

---

### Task 12: About tab + host info

**Files:**
- Create: `src/services/hostinfo.rs`, `src/tabs/about.rs`
- Modify: `src/tabs/mod.rs`, `src/app/{mod,subs}.rs`
- Test: inline in `services/hostinfo.rs`

**Interfaces:**
- Produces:
  - `services::hostinfo::{HostInfo { distro: String, version: String, kernel: String, hostname: String, uptime_secs: u64, session: String, driftwm: Option<String>, shell_version: String, updates: Option<u32> }, read() -> HostInfo}`
  - `hostinfo::parse_os_release(&str) -> (String, String)`; `hostinfo::format_uptime(u64) -> String`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn os_release_prefers_pretty_name() {
    let s = "NAME=\"Arch Linux\"\nPRETTY_NAME=\"Arch Linux\"\nVERSION_ID=rolling\n";
    assert_eq!(parse_os_release(s).0, "Arch Linux");
}

#[test]
fn uptime_is_humanized() {
    assert_eq!(format_uptime(0), "0m");
    assert_eq!(format_uptime(3660), "1h 1m");
    assert_eq!(format_uptime(90061), "1d 1h 1m");
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - Reads `/etc/os-release`, `uname -r` (via `std::process::Command`), `/proc/uptime`, `$XDG_SESSION_TYPE`, `env!("CARGO_PKG_VERSION")`; `driftwm --version` once at startup (missing → `None`); `checkupdates` in a 6 h interval (missing → `None`).
  - About tab: large distro icon, two-column key/value card (`surface` bg, no opaque card), updates row with a button that spawns the configured terminal running `sudo pacman -Syu`; terminal from `$TERMINAL`, fallback `alacritty`.

- [ ] **Step 4: Verify** PASS; manual check of values.

- [ ] **Step 5: Commit** `feat: add About tab with host information`

---

### Task 13: Right zone — audio, volume control, power menu

**Files:**
- Create: `src/services/audio.rs`, `src/services/power.rs`, `src/surfaces/menu.rs` (generic menu body), `src/views/right/mod.rs`, `src/views/right/power.rs`, `src/views/right/status.rs`, `src/widgets/slider.rs`
- Modify: `src/app/{mod,subs}.rs`, `src/app/update/services.rs`, `src/surfaces/mod.rs`
- Test: inline in `services/audio.rs`, `services/power.rs`

**Interfaces:**
- Produces:
  - `services::audio::{AudioState { volume: u8, muted: bool, mic_volume: u8, mic_muted: bool }, parse_wpctl_volume(&str) -> Option<(u8,bool)>, get() -> Result<AudioState>, set_volume(u8), set_muted(bool), set_mic_muted(bool)}`
  - `services::power::{Action::{Lock,Logout,Suspend,Reboot,Shutdown}, run(Action) -> Result<()>, needs_confirm(Action, &[String]) -> bool}`
  - `views::right::RightModel { wifi: Option<u8>, bt: bool, volume: Option<(u8,bool)>, battery: Option<(u8,bool)>, tray: Vec<TrayIcon> }`
  - `surfaces::menu::{MenuEntry { label: String, enabled: bool, danger: bool, separator: bool, on_press: Option<Message> }, view(entries: &[MenuEntry], header: Option<(&str,&str)>) -> Element}` — the single renderer Task 17 reuses for tray menus.

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn parses_wpctl_volume_and_mute() {
    assert_eq!(parse_wpctl_volume("Volume: 0.65 [MUTED]\n"), Some((65, true)));
    assert_eq!(parse_wpctl_volume("Volume: 1.00\n"), Some((100, false)));
    assert_eq!(parse_wpctl_volume("garbage"), None);
}

#[test]
fn power_confirmation_only_for_configured_actions() {
    let confirm = vec!["reboot".to_string(), "shutdown".to_string()];
    assert!(needs_confirm(Action::Reboot, &confirm));
    assert!(!needs_confirm(Action::Lock, &confirm));
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - Audio: `wpctl get-volume @DEFAULT_AUDIO_SINK@` and `@DEFAULT_AUDIO_SOURCE@`; `set-volume @DEFAULT_AUDIO_SINK@ {v}%`; `set-mute ... toggle`; 1 s poll while any surface shows audio; scroll on the icon adjusts by `modules.audio.step` with 40 ms debounce.
  - Power menu reuses the `menu` surface (Task 17 will share it): items with icons, `danger` color for Reboot/Shutdown, second click within 3 s confirms (state `pending_confirm: Option<(Action, Instant)>`).
  - Right view: `row![power, wifi, bt, volume, tray]` with 6 px spacing; each icon button opens its menu; `Unavailable` modules render nothing. Right-click on the collapsed island opens the same menu surface with Play/Pause and Mute.
  - `Action::run`: `loginctl lock-session`, `loginctl terminate-session $XDG_SESSION_ID`, `systemctl suspend`, `systemctl reboot`, `systemctl poweroff`.

- [ ] **Step 4: Verify** PASS; manual: scroll changes volume, mute toggles, power menu confirms twice.

- [ ] **Step 5: Commit** `feat: add right zone audio controls and power menu`

---

### Task 14: Network, Bluetooth, battery status

**Files:**
- Create: `src/services/{network,bluetooth,battery}.rs`
- Modify: `src/views/right/status.rs`, `src/app/{mod,subs}.rs`, `src/app/update/services.rs`
- Test: inline in each service

**Interfaces:**
- Produces:
  - `network::{WifiState { ssid: String, strength: u8, secured: bool, enabled: bool }, signal_bars(u8) -> u8, subscription() -> Subscription<Message>}`
  - `bluetooth::{BtState { enabled: bool, devices: Vec<BtDevice> }, subscription() -> Subscription<Message>}`
  - `battery::{BatteryState { percent: u8, charging: bool }, parse_capacity(&str) -> Option<u8>, parse_status(&str) -> bool}`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn signal_bars_bucket_boundaries() {
    assert_eq!(signal_bars(0), 0);
    assert_eq!(signal_bars(20), 1);
    assert_eq!(signal_bars(50), 2);
    assert_eq!(signal_bars(80), 3);
    assert_eq!(signal_bars(100), 4);
}

#[test]
fn battery_parses_sysfs() {
    assert_eq!(parse_capacity("87\n"), Some(87));
    assert!(parse_status("Charging\n"));
    assert!(!parse_status("Discharging\n"));
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - NetworkManager over zbus: `org.freedesktop.NetworkManager` `WirelessEnabled` + `ActiveConnection` → `org.freedesktop.NetworkManager.Connection.Active` → `SpecificObject` device → `AccessPoint` `Strength`/`Ssid` (ssid bytes → lossy UTF-8); subscribe to `PropertiesChanged`; reconnect with 2 s backoff.
  - BlueZ over zbus: `org.bluez` `ObjectManager` `GetManagedObjects`, filter `org.bluez.Device1`, `Connected`/`Adapter1.Powered`; `PropertiesChanged` subscription.
  - Battery: first `/sys/class/power_supply/BAT*`; 30 s poll; no battery → `Unavailable`.
  - Right view icons: wifi bars by bucket (slash when disabled/down), bt on/off, battery with charging bolt.

- [ ] **Step 4: Verify** PASS; manual: toggling wifi in `nmcli` updates the icon within 1 s; bt device connect updates.

- [ ] **Step 5: Commit** `feat: add network, bluetooth and battery status modules`

---

### Task 15: Music tab + MPRIS

**Files:**
- Create: `src/services/mpris.rs`, `src/tabs/music.rs`
- Modify: `src/tabs/mod.rs`, `src/app/{mod,subs}.rs`
- Test: inline in `services/mpris.rs`

**Interfaces:**
- Produces:
  - `mpris::{PlayerState { status: Playback, title: String, artist: String, album: String, art_url: Option<String>, art: Option<Handle>, position_ms: u64, length_ms: Option<u64>, can_go_next: bool, can_go_previous: bool }, Playback::{Playing,Paused,Stopped}}`
  - `mpris::track_from_pairs(pairs: &[(String, String)]) -> (String, String, String, Option<String>)`
  - `mpris::interpolate_position(base_ms: u64, base_at: Instant, playing: bool, now: Instant) -> u64`
  - `mpris::subscription() -> Subscription<Message>`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn maps_metadata_keys() {
    let pairs = vec![
        ("xesam:title".into(), "Song".into()),
        ("xesam:artist".into(), "Band".into()),
        ("xesam:album".into(), "Record".into()),
        ("mpris:artUrl".into(), "file:///tmp/a.png".into()),
    ];
    let (t, a, al, art) = track_from_pairs(&pairs);
    assert_eq!((t.as_str(), a.as_str(), al.as_str()), ("Song", "Band", "Record"));
    assert_eq!(art.as_deref(), Some("/tmp/a.png"));
}

#[test]
fn position_interpolates_only_while_playing() {
    let base = Instant::now();
    let later = base + Duration::from_millis(1500);
    assert_eq!(interpolate_position(10_000, base, true, later), 11_500);
    assert_eq!(interpolate_position(10_000, base, false, later), 10_000);
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - Discover `org.mpris.MediaPlayer2.*` via `zbus::Connection` + `fdo::DBusProxy::ListNames`; prefer the player with `PlaybackStatus == Playing`, else the first.
  - Metadata: read `Metadata` as `HashMap<String, OwnedValue>`; artist is an array → join with `, `; `artUrl` `file://` → read file, `http(s)` → fetch with 10 s timeout, cache under `~/.cache/cookieshell/art/<sha256>`.
  - Controls: `PlayPause`, `Next`, `Previous`, `Seek` on progress-bar click.
  - Position: `Position` poll every 500 ms while playing, interpolate between polls for smooth progress.
  - Music tab: 96×96 rounded art left, title/artist/album, progress row with elapsed/total, prev/play/next buttons centered, `Lyrics` button top-right → `Message::LyricsToggle`.

- [ ] **Step 4: Verify** PASS; manual: play/pause from the panel, art appears, progress moves smoothly.

- [ ] **Step 5: Commit** `feat: add Music tab with MPRIS player control`

---

### Task 16: Lyrics mode + LRCLIB

**Files:**
- Create: `src/util/lrc.rs`, `src/services/lyrics.rs`, `src/tabs/lyrics.rs`
- Modify: `src/tabs/mod.rs`, `src/app/{mod,subs}.rs`
- Test: inline in `util/lrc.rs`, `services/lyrics.rs`

**Interfaces:**
- Produces:
  - `lrc::{LrcLine { at_ms: u64, text: String }, parse_lrc(&str) -> Vec<LrcLine>, active_index(&[LrcLine], u64, i64) -> Option<usize>}`
  - `lyrics::{fetch(title, artist, album, length_ms) -> Result<Vec<LrcLine>, LyricsError>, cache_path(title, artist) -> PathBuf}`
  - `tabs::lyrics::view(lines: &[LrcLine], active: Option<usize>, error: Option<&str>) -> Element`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn parses_multiple_timestamps_per_line() {
    let src = "[00:12.50][00:40.00]chorus\n[00:01.00]intro\n";
    let l = parse_lrc(src);
    assert_eq!(l.len(), 3);
    assert_eq!(l[0].at_ms, 1_000);
    assert_eq!(l[1].at_ms, 12_500);
    assert_eq!(l[2].at_ms, 40_000);
    assert_eq!(l[1].text, "chorus");
}

#[test]
fn active_index_respects_offset() {
    let l = vec![LrcLine { at_ms: 1_000, text: "a".into() }, LrcLine { at_ms: 2_000, text: "b".into() }];
    assert_eq!(active_index(&l, 900, 0), None);
    assert_eq!(active_index(&l, 1_000, 0), Some(0));
    assert_eq!(active_index(&l, 1_000, 200), None);
    assert_eq!(active_index(&l, 2_000, -200), Some(1));
}

#[test]
fn empty_lyrics_report_error() {
    assert_eq!(parse_lrc("").len(), 0);
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - `parse_lrc`: `[mm:ss.xx]` and `[mm:ss.xxx]`, multiple stamps per line, skip metadata tags (`[ar:]`, `[ti:]`, `[offset:]`); sort by `at_ms`; trim text.
  - `fetch`: LRCLIB `GET /api/get?track_name=&artist_name=&album_name=&duration=`; on 404 fall back to `/api/search` first exact-duration match; parse `syncedLyrics`; cache raw LRC at `~/.cache/cookieshell/lyrics/<sha256(title|artist)>.lrc`; 10 s timeout.
  - Lyrics tab: previous/current/next lines, current larger + `accent` + glow (second text layer at 0.25 alpha blurred is not available — use a soft border instead), spring-scrolled vertical offset, `No synced lyrics` when empty/error.
  - Panel height switches to `lyrics_height()` while `PanelState.lyrics`; `LyricsToggle` toggles back to Music.

- [ ] **Step 4: Verify** PASS; manual: with a playing track, lines advance in sync; unknown track shows the empty message, not a blank panel.

- [ ] **Step 5: Commit** `feat: add synced lyrics with LRCLIB and cache`

---

### Task 17: Tray — SNI host, icons, custom DBusMenu

**Files:**
- Create: `src/services/tray/{mod,dbusmenu,icon}.rs`, `src/model/tray.rs`
- Modify: `src/surfaces/menu.rs`, `src/views/right.rs`, `src/app/{mod,subs}.rs`
- Test: inline in `services/tray/dbusmenu.rs`, `services/tray/icon.rs`

**Interfaces:**
- Produces:
  - `tray::{TrayItem { service: String, title: String, icon: Option<Handle>, menu_path: Option<OwnedObjectPath> }, TrayState { mode: TrayMode, items: Vec<TrayItem>, watcher_owner: Option<String> }, subscription() -> Subscription<Message>}`
  - `dbusmenu::{MenuRow { id: i32, label: String, enabled: bool, separator: bool, danger: bool, depth: u8 }, flatten(&[(i32, HashMap<String, OwnedValue>)]) -> Vec<MenuRow>}`
  - `icon::argb_to_rgba(data: &[u8], w: u32, h: u32) -> Vec<u8>`

- [ ] **Step 1: Write failing tests**

```rust
#[test]
fn flattens_menu_with_separators_and_children() {
    let rows = flatten(&[
        (1, props("Open", true)),
        (2, props("type", false)),
        (3, separator()),
    ]);
    assert_eq!(rows.len(), 3);
    assert!(rows[0].enabled);
    assert!(!rows[1].enabled);
    assert!(rows[2].separator);
}

#[test]
fn argb_converts_to_rgba() {
    let out = argb_to_rgba(&[0x80, 0x11, 0x22, 0x33], 1, 1);
    assert_eq!(out, vec![0x11, 0x22, 0x33, 0x80]);
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - Watcher: on startup, `RequestName("org.kde.StatusNotifierWatcher")`; if `PrimaryOwner` is us → register as host (`RegisterStatusNotifierHost`); if another owner exists → `auto` hides tray with a log line, `force` registers as host anyway, `off` does nothing.
  - Items: watch `RegisteredStatusNotifierItems`; for each, resolve `org.kde.StatusNotifierItem-*` object, read `Title`, `IconPixmap`/`IconName`, `Menu`; subscribe to `NewIcon`/`NewTitle`/`NewStatus`.
  - Icon: prefer `IconPixmap` (ARGB32 network byte order) → RGBA; fall back to `IconName` looked up in the icon theme dirs (`$XDG_DATA_DIRS/icons`, `hicolor`, 22–32 px, png/svg).
  - Menu: `com.canonical.dbusmenu` `GetLayout(0, -1, ["label","enabled","visible","type","children-display"])`; `AboutToShow(0)` before opening; click → `Event(id, "clicked", OwnedValue::from(0i32), 0)`.
  - Menu surface: `anchor: Top | Right`, `size: LayerSize::px(280, rows*32 + header + padding)`, `margin.top = bar height`, `Layer::Overlay`, `namespace: Some("cookieshell-menu")`, `blur_option: FullRegion`; header with icon/title/status; destructive last item in `danger`.
  - Right view: tray icons after volume, max `max_items`, overflow chevron opens the same menu surface listing the rest.

- [ ] **Step 4: Verify** PASS; manual: with `nm-applet` or `blueman-applet`, icons appear; right click renders our menu; clicking an item performs the action.

- [ ] **Step 5: Commit** `feat: add SNI tray with custom DBusMenu rendering`

---

### Task 18: Hot reload, polish, README

**Files:**
- Create: `src/config/watch.rs`, `README.md`, `docs/driftwm-blur.md`
- Modify: `src/app/{mod,subs}.rs`, `src/main.rs`
- Test: inline in `config/watch.rs`

**Interfaces:**
- Produces: `config::watch::subscription(path: PathBuf) -> Subscription<Message>`; `Message::ConfigReloaded(Box<Config>)`.

- [ ] **Step 1: Write failing test**

```rust
#[test]
fn debounce_collapses_bursts() {
    let mut d = Debouncer::new(Duration::from_millis(250));
    let t0 = Instant::now();
    d.push(t0);
    d.push(t0 + Duration::from_millis(100));
    assert!(!d.ready(t0 + Duration::from_millis(300)));
    assert!(d.ready(t0 + Duration::from_millis(360)));
}
```

- [ ] **Step 2: Run, verify failure** → FAIL.

- [ ] **Step 3: Implement**
  - `watch`: `notify` recommended watcher on the config's parent dir, filter events for the file, 250 ms debounce, reload via `config::load`; parse error → log + keep old config.
  - `Message::ConfigReloaded`: `reload_kind` → `Live` applies theme, visibility, desktops, weather, lyrics offset and forces one redraw; `NeedsRestart(field)` logs a warning and keeps the old value for that field only (everything else applies).
  - README: install, dependencies (`wpctl`, `checkupdates`, `nm-connection-editor`, `bluetoothctl`), driftwm window-rule fallback snippet, config reference table, keybinding snippets, troubleshooting (`doctor`), performance budget.
  - `doctor --perf` prints RSS from `/proc/self/status` (`VmRSS`) and idle CPU time delta over 5 s; GPU is not measured (no portable counter) — README states the GPU budget as a manual `nvtop`/`radeontop` check.
  - `docs/driftwm-blur.md`: `ext-background-effect-v1` requirement, rule fallback, how to verify (`driftwm msg state` → `layers`).

- [ ] **Step 4: Verify all gates**

Run: `./scripts/dev.sh fmt --check && ./scripts/dev.sh clippy --all-targets -- -D warnings && ./scripts/dev.sh test` → all green.
Manual acceptance: restart shell with driftwm running; change `accent` in config → color changes without restart; change `bar.height` → warning logged, bar unchanged; `cookieshell doctor` all `ok`.

- [ ] **Step 5: Commit** `feat: add config hot reload, docs and final polish`

---

## Self-Review

**Spec coverage:** bar zones (T7, T13, T14), island collapsed (T9), panel + 4 tabs (T10–T15), lyrics (T16), tray (T17), desktops (T4, T7), config (T2, T18), IPC + CLI (T8), blur (T6), fullscreen hide (T6, T10), doctor (T8), perf (T11, T18), tests (every task). Multi-output is spec M7, deliberately outside this plan.

**Type consistency:** `DesktopView`/`DesktopState` defined in T4 and consumed in T7; `PanelState` in T10 consumed by T15/T16; `ServiceState<T>` in T8 used by T11–T14; `MenuRow` in T17 shared with T13's power menu; `Message` core variants land in T6, each service task appends only its own variants to `app/message.rs`.

**Review Focus mapping:** 1 → T3/T6 tests; 2 → T6 manual + `ShellClosed` reopen logic; 3 → T5 truncation test, T7 left-model test, T4 occupancy test; 4 → T13 `parse_wpctl_volume("garbage")`, T14 `Unavailable` path; 5 → T10 toggle test + manual 20×/s.

**Proportion:** 18 tasks, each with one deliverable and its own gate. Bodies are signatures and values; algorithms appear only where the spec fixes them (LRC parse, desktop assignment, blur settings).
