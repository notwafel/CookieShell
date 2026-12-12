# Blur in CookieShell

The shell draws a semi-transparent background (e.g. `bar.background = "#1c1c1ecc"`). The compositor provides the blur underneath. There are two paths; the first needs no driftwm config changes.

## 1. Preferred: `ext-background-effect-v1`

`iced_exwlshell` exposes `BlurOption::FullRegion`, and CookieShell declares the entire pill and panel surfaces through `ext-background-effect-v1`. The compositor blurs those whole surfaces.

Requirements:

- driftwm with `ext-background-effect-v1` support (the client declares its own blur).
- CookieShell layer surfaces: `cookieshell-bar`, `cookieshell-panel`, `cookieshell-menu` (the scrim deliberately has no blur).

Global `[decorations] blur` in driftwm does **not** cover layer surfaces. The blur must come from the client region or a window rule.

Check whether the compositor exposes the protocol:

```sh
wayland-info | grep -i background_effect
```

A missing line means the protocol is absent — use the fallback from section 2.

## 2. Fallback: a window rule in driftwm

Add to `~/.config/driftwm/config.toml`:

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

The rule matches by `app_id`, i.e. the surface namespace. The scrim (`cookieshell-scrim`) has blur disabled deliberately — it would blur the whole screen.

Without either path the shell still works: the background is flat, everything else (colors, transparency, animations) is unchanged.

## Verification

1. List of surfaces and their layers:

   ```sh
   driftwm msg state
   ```

   In the JSON reply find the `layers` array and make sure it contains `cookieshell-bar`, `cookieshell-panel` and `cookieshell-menu` on the `top`/`overlay` layer.

2. Blur rule in the driftwm config:

   ```sh
   cookieshell doctor
   ```

   The `blur` line shows `ok` with the file name when a `blur = true` rule exists. A missing rule is a `warn` saying the blur goes through `ext-background-effect-v1` — that is not an error as long as the protocol is available.

3. Visually: open the panel (`cookieshell msg toggle-island`) over a colorful background. No blur with a working rule usually means the protocol and the rule target different `app_id`s — compare the namespace from `driftwm msg state` with the config entry.
