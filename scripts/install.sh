#!/usr/bin/env bash
# Install CookieShell into a user prefix. No sudo, no network, no packages.
set -euo pipefail

START_MARKER='# >>> cookieshell >>>'
END_MARKER='# <<< cookieshell <<<'

usage() {
    cat <<'EOF'
Usage: scripts/install.sh [options]

Install the cookieshell and cookieshell-settings binaries and a default config.
Safe to rerun.

Options:
  --prefix <dir>   Install prefix (default: $HOME/.local)
  --no-build       Use target/release binaries instead of running cargo
  --dry-run        Print every action without changing anything
  --uninstall      Remove the installed binaries and the marked driftwm block
  --purge          With --uninstall, also remove the cookieshell config dir
  -h, --help       Show this help and exit

Paths:
  binary           <prefix>/bin/cookieshell
  settings binary  <prefix>/bin/cookieshell-settings
  config           ${XDG_CONFIG_HOME:-$HOME/.config}/cookieshell/config.toml
  driftwm config   $HOME/.config/driftwm/config.toml

The config file is created only when missing; an existing file is kept.
driftwm autostart is never edited automatically: the installer prints the
marked exec-once snippet to add. The repo docs name driftwm's config path
but do not document its autostart key, so verify the line before pasting.

Runtime dependencies:
  required   wpctl                  (PipeWire volume control)
  optional   checkupdates           (About tab update count)
  optional   nm-connection-editor   (network menu)
  optional   bluetoothctl           (Bluetooth menu)

Uninstall keeps the config unless --purge is also given.
EOF
}

die() {
    printf 'install.sh: %s\n' "$*" >&2
    exit 1
}

usage_error() {
    printf 'install.sh: %s\n' "$*" >&2
    usage >&2
    exit 2
}

warn() {
    printf 'warning: %s\n' "$*" >&2
}

say() {
    printf '%s\n' "$*"
}

[ -n "${HOME:-}" ] || die "HOME is not set"

prefix="$HOME/.local"
do_build=1
dry_run=0
uninstall=0
purge=0

while [ "$#" -gt 0 ]; do
    case "$1" in
        --prefix)
            [ "$#" -ge 2 ] || usage_error "--prefix needs a directory"
            prefix="$2"
            shift 2
            ;;
        --prefix=*)
            prefix="${1#*=}"
            shift
            ;;
        --no-build)
            do_build=0
            shift
            ;;
        --dry-run)
            dry_run=1
            shift
            ;;
        --uninstall)
            uninstall=1
            shift
            ;;
        --purge)
            purge=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            usage_error "unknown argument: $1"
            ;;
    esac
done

if [ "$purge" -eq 1 ] && [ "$uninstall" -eq 0 ]; then
    usage_error "--purge requires --uninstall"
fi

case "$prefix" in
    /*) ;;
    *) die "--prefix must be an absolute path: $prefix" ;;
esac
prefix="${prefix%/}"
[ -n "$prefix" ] || die "--prefix must not be /"
[ "$prefix" != "/" ] || die "--prefix must not be /"

case "$prefix" in
    *$'\n'*) die "--prefix must not contain a newline" ;;
esac

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_dir/.." && pwd)"
dest="$prefix/bin/cookieshell"
dest_settings="$prefix/bin/cookieshell-settings"

if [ -n "${XDG_CONFIG_HOME:-}" ]; then
    config_home="$XDG_CONFIG_HOME"
else
    config_home="$HOME/.config"
fi
config_dir="$config_home/cookieshell"
config_file="$config_dir/config.toml"

driftwm_config="$HOME/.config/driftwm/config.toml"

tmp_bin=""
cleanup() {
    if [ -n "$tmp_bin" ]; then
        rm -f "$tmp_bin"
    fi
}
trap cleanup EXIT

backup_file() {
    file="$1"
    backup="$file.bak-$(date +%Y%m%d-%H%M%S)"
    if [ -e "$backup" ]; then
        backup="$backup-$$"
    fi
    cp -p "$file" "$backup"
    say "backed up $file -> $backup"
}

remove_marked_block() {
    file="$1"
    [ -f "$file" ] || return 0
    if ! grep -Fxq "$START_MARKER" "$file"; then
        return 0
    fi
    if ! grep -Fxq "$END_MARKER" "$file"; then
        warn "start marker without end marker in $file; left untouched"
        return 0
    fi
    if [ "$dry_run" -eq 1 ]; then
        say "would remove the cookieshell block from $file (backup first)"
        return 0
    fi
    backup_file "$file"
    tmp_block="$file.tmp.$$"
    awk -v start="$START_MARKER" -v end="$END_MARKER" '
        $0 == start { skip = 1; next }
        $0 == end   { skip = 0; next }
        !skip       { print }
    ' "$file" > "$tmp_block"
    cat "$tmp_block" > "$file"
    rm -f "$tmp_block"
    say "removed the cookieshell block from $file"
}

if [ "$uninstall" -eq 1 ]; then
    for file in "$dest" "$dest_settings"; do
        if [ -e "$file" ] || [ -L "$file" ]; then
            if [ "$dry_run" -eq 1 ]; then
                say "would remove $file"
            else
                rm -f "$file"
                say "removed $file"
            fi
        else
            say "binary not installed: $file"
        fi
    done

    remove_marked_block "$driftwm_config"

    if [ "$purge" -eq 1 ]; then
        for file in \
            "$config_file" \
            "$config_file.bak" \
            "$config_file".tmp* \
            "$config_dir/env" \
            "$config_dir/logo.txt"; do
            if [ -e "$file" ] || [ -L "$file" ]; then
                if [ "$dry_run" -eq 1 ]; then
                    say "would remove $file"
                else
                    rm -f "$file"
                    say "removed $file"
                fi
            fi
        done
        if [ -d "$config_dir" ]; then
            if [ "$dry_run" -eq 1 ]; then
                say "would remove $config_dir if empty"
            elif rmdir "$config_dir" 2>/dev/null; then
                say "removed $config_dir"
            else
                warn "left $config_dir in place (not empty)"
            fi
        fi
    else
        say "kept config: $config_file"
    fi
    exit 0
fi

[ -f "$repo_root/Cargo.toml" ] || die "cannot find Cargo.toml in $repo_root"

if [ "$do_build" -eq 1 ]; then
    command -v cargo >/dev/null 2>&1 || die "cargo not found; install Rust or rerun with --no-build"
    if [ "$dry_run" -eq 1 ]; then
        say "would run: cargo build --release (in $repo_root)"
    else
        say "building release binary"
        (cd "$repo_root" && cargo build --release)
    fi
fi

src="$repo_root/target/release/cookieshell"
src_settings="$repo_root/target/release/cookieshell-settings"
if [ "$dry_run" -eq 1 ]; then
    if [ ! -f "$src" ]; then
        warn "source binary missing: $src (a real run would fail)"
    fi
    if [ ! -f "$src_settings" ]; then
        warn "source binary missing: $src_settings (a real run would fail)"
    fi
    say "would create directory $prefix/bin"
    say "would install $src -> $dest (mode 755)"
    say "would install $src_settings -> $dest_settings (mode 755)"
else
    for src_file in "$src" "$src_settings"; do
        [ -f "$src_file" ] || die "release binary not found at $src_file; build it or omit --no-build"
    done
    for pair in "$src:$dest" "$src_settings:$dest_settings"; do
        src_file="${pair%%:*}"
        dest_file="${pair#*:}"
        mkdir -p "$prefix/bin"
        tmp_bin="$dest_file.new.$$"
        install -m 755 "$src_file" "$tmp_bin"
        mv -f "$tmp_bin" "$dest_file"
        tmp_bin=""
        say "installed $dest_file"
    done
fi

if [ -f "$config_file" ]; then
    say "kept existing config: $config_file"
else
    if [ "$dry_run" -eq 1 ]; then
        say "would create config directory $config_dir"
        say "would write $config_file"
    else
        mkdir -p "$config_dir"
        cat > "$config_file" <<'TOML'
# CookieShell configuration.
# Created by scripts/install.sh. Every key is optional; the commented values
# are the built-in defaults. Uncomment and edit what you need.

[bar]
# output = "auto"
# hide_on_fullscreen = true
# height = 36
# margin = 8
# padding = 12
# radius = 18
#   Override; the default (18) follows Appearance > Windows corner radius.
# font = "Inter"
# font_size = 13.0
# background = "#1c1c1ecc"
# foreground = "#f5f5f7"
# muted = "#a1a1a6"
# accent = "#8ab4ff"
# border = "#ffffff1a"

[island]
# width_collapsed = 320
# width_expanded = 640
# radius = 22
# show_weather = true
# show_volume = true
# tabs = ["today", "system", "about", "music"]

[desktops]
# mode = "canvas"
# active_radius = 900.0
# snap_back = false
# idle_ms = 800
# show = "dots"
# max_title_chars = 40

# [[desktops.items]]
# name = "main"
# label = "1"
# x = 0.0
# y = 0.0
# zoom = 1.0

[modules.weather]
# provider = "open-meteo"
# latitude = 51.2465
# longitude = 22.5684
# units = "metric"

[modules.music]
# lyrics = true
# lyrics_provider = "lrclib"
# lyrics_offset_ms = 0

[modules.tray]
# mode = "auto"
# max_items = 8

[modules.audio]
# step = 5

[modules.power]
# confirm = ["reboot", "shutdown"]
TOML
        chmod 644 "$config_file"
        say "created $config_file"
    fi
fi

say ""
say "driftwm autostart (not applied automatically):"
say "  add this marked block to $driftwm_config"
say "  $START_MARKER"
say "  exec-once = \"$dest\""
say "  $END_MARKER"
say "  The repo docs name the file but not the autostart key; verify the"
say "  exec-once line against your driftwm version before pasting."
say ""
say "optional: open the settings app with SUPER+S (not applied automatically):"
say "  [keybindings]"
say "  \"mod+s\" = \"spawn cookieshell-settings\""
say "  If [keybindings] already exists, add only the \"mod+s\" line."
say "  Verify the key name and syntax against your driftwm version."

if [ "$dry_run" -eq 1 ]; then
    say ""
    say "dry run: no changes made"
    exit 0
fi

if ! command -v wpctl >/dev/null 2>&1; then
    warn "wpctl not found; volume control needs PipeWire"
fi

if [ -x "$dest" ]; then
    say ""
    say "running: $dest doctor"
    if doctor_output="$("$dest" doctor 2>&1)"; then
        printf '%s\n' "$doctor_output"
    else
        doctor_status=$?
        printf '%s\n' "$doctor_output"
        warn "cookieshell doctor exited $doctor_status; install finished anyway"
    fi
fi

say ""
say "done. Ensure $prefix/bin is on PATH."
