#!/usr/bin/env bash
# Install CookieShell into a user prefix: build dependencies, both binaries,
# a default config, and the driftwm autostart + SUPER+S entries.
set -euo pipefail

usage() {
    cat <<'EOF'
Usage: scripts/install.sh [options]

Install the cookieshell and cookieshell-settings binaries, a default config,
and the driftwm autostart + SUPER+S keybinding. Safe to rerun.

Options:
  --prefix <dir>   Install prefix (default: $HOME/.local)
  --no-build       Use target/release binaries instead of running cargo
  --no-deps        Do not install packages, Rust or driftwm
  --no-driftwm     Do not edit the driftwm config
  --dry-run        Print every action without changing anything
  --uninstall      Remove the installed binaries and the marked driftwm entries
  --purge          With --uninstall, also remove the cookieshell config dir
  -h, --help       Show this help and exit

Paths:
  binary           <prefix>/bin/cookieshell
  settings binary  <prefix>/bin/cookieshell-settings
  config           ${XDG_CONFIG_HOME:-$HOME/.config}/cookieshell/config.toml
  driftwm config   ${XDG_CONFIG_HOME:-$HOME/.config}/driftwm/config.toml

Dependencies: with sudo (or as root) the installer uses the distro package
manager (pacman, apt, dnf, zypper) for the build dependencies and optional
runtime tools, installs Rust through rustup when cargo is missing, and
installs driftwm when missing: from the AUR on Arch (yay/paru), otherwise
built from source. --no-deps skips all of this.

driftwm: the installer backs up the config and adds a marked [keybindings]
"mod+s" line plus the cookieshell path to the top-level autostart array,
validating the result as TOML. If your driftwm version uses different keys,
remove the marked block and the autostart entry yourself. --no-driftwm
skips this.

Runtime dependencies (best effort):
  required   wpctl                  (PipeWire volume control)
  optional   checkupdates           (About tab update count)
  optional   nm-connection-editor   (network menu)
  optional   bluetoothctl           (Bluetooth menu)

The config file is created only when missing; an existing file is kept.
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
do_deps=1
do_driftwm=1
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
        --no-deps)
            do_deps=0
            shift
            ;;
        --no-driftwm)
            do_driftwm=0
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

# shellcheck source=scripts/driftwm.sh
. "$script_dir/driftwm.sh"
# shellcheck source=scripts/deps.sh
. "$script_dir/deps.sh"

if [ -n "${XDG_CONFIG_HOME:-}" ]; then
    config_home="$XDG_CONFIG_HOME"
else
    config_home="$HOME/.config"
fi
config_dir="$config_home/cookieshell"
config_file="$config_dir/config.toml"

driftwm_config="$config_home/driftwm/config.toml"

tmp_bin=""
cleanup() {
    if [ -n "$tmp_bin" ]; then
        rm -f "$tmp_bin"
    fi
}
trap cleanup EXIT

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

    driftwm_remove "$driftwm_config" "$dest" "$dry_run" \
        || warn "driftwm config left with the cookieshell entries"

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

if [ "$do_deps" -eq 1 ]; then
    if package_manager="$(deps_manager)"; then
        deps_install "$package_manager" "$dry_run" \
            || die "dependency installation failed; fix it or rerun with --no-deps"
        deps_ensure_rust "$dry_run" \
            || die "Rust 1.88+ is required; install it or rerun with --no-deps"
        deps_install_driftwm "$package_manager" "$dry_run" \
            || warn "driftwm was not installed; get it from https://github.com/malbiruk/driftwm"
    else
        warn "unknown package manager; install the build dependencies and driftwm manually or use --no-deps"
    fi
fi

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

if [ "$do_driftwm" -eq 1 ]; then
    if ! driftwm_apply "$driftwm_config" "$dest" "$dest_settings" "$dry_run"; then
        warn "driftwm config not updated; add the autostart and keybinding manually"
    fi
    say "if your driftwm version uses different key names, remove the marked"
    say "cookieshell blocks and add the equivalent lines yourself."
else
    say ""
    say "driftwm config not edited (--no-driftwm). Add:"
    say "  autostart = [\"$dest\"]"
    say "  $KEYBIND_SECTION"
    say "  \"mod+s\" = \"spawn $dest_settings\""
fi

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
