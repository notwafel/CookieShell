#!/usr/bin/env bash
# System dependencies for CookieShell, per package manager. Sourced by
# scripts/install.sh; defines functions only.
#
# Required packages are the build dependencies (Wayland, xkbcommon, D-Bus,
# fontconfig). Optional packages enable individual modules and are installed
# one by one: a package missing from the distro repo only prints a warning.

_deps_say() { printf '%s\n' "$*"; }
_deps_warn() { printf 'warning: %s\n' "$*" >&2; }

deps_manager() {
    for pm in pacman apt-get dnf zypper; do
        if command -v "$pm" >/dev/null 2>&1; then
            printf '%s\n' "$pm"
            return 0
        fi
    done
    return 1
}

deps_required() {
    case "$1" in
        pacman) printf '%s\n' base-devel pkgconf wayland libxkbcommon dbus fontconfig ;;
        apt-get) printf '%s\n' build-essential pkg-config libwayland-dev libxkbcommon-dev libdbus-1-dev fontconfig ;;
        dnf) printf '%s\n' gcc gcc-c++ make pkgconf-pkg-config wayland-devel libxkbcommon-devel dbus-devel fontconfig ;;
        zypper) printf '%s\n' gcc gcc-c++ make pkg-config wayland-devel libxkbcommon-devel dbus-1-devel fontconfig ;;
        *) return 1 ;;
    esac
}

deps_optional() {
    case "$1" in
        pacman) printf '%s\n' wireplumber zenity fish fastfetch pacman-contrib network-manager-applet bluez-utils ;;
        apt-get) printf '%s\n' wireplumber zenity fish fastfetch bluez network-manager-gnome ;;
        dnf) printf '%s\n' wireplumber zenity fish fastfetch bluez NetworkManager-applet ;;
        zypper) printf '%s\n' wireplumber zenity fish fastfetch bluez NetworkManager-applet ;;
        *) return 1 ;;
    esac
}

# Run a command as root, via sudo when needed. Fails when neither works.
deps_root() {
    if [ "$(id -u)" -eq 0 ]; then
        "$@"
    elif command -v sudo >/dev/null 2>&1; then
        sudo "$@"
    else
        _deps_warn "root or sudo is required to install packages"
        return 1
    fi
}

# Install the build dependencies and best-effort optional packages.
deps_install() {
    local pm="$1"
    local dry="${2:-0}"
    local required
    local optional
    local package
    required="$(deps_required "$pm")" || return 1
    optional="$(deps_optional "$pm")"

    if [ "$dry" -eq 1 ]; then
        _deps_say "would install with $pm:"
        # shellcheck disable=SC2086
        printf '  required: %s\n' "$(printf '%s ' $required)"
        # shellcheck disable=SC2086
        printf '  optional: %s\n' "$(printf '%s ' $optional)"
        return 0
    fi

    _deps_say "installing build dependencies with $pm"
    case "$pm" in
        pacman)
            # shellcheck disable=SC2086
            deps_root pacman -S --needed --noconfirm $required || return 1
            ;;
        apt-get)
            deps_root apt-get update || return 1
            # shellcheck disable=SC2086
            deps_root apt-get install -y --no-install-recommends $required || return 1
            ;;
        dnf)
            # shellcheck disable=SC2086
            deps_root dnf install -y $required || return 1
            ;;
        zypper)
            # shellcheck disable=SC2086
            deps_root zypper --non-interactive install $required || return 1
            ;;
        *) return 1 ;;
    esac

    for package in $optional; do
        if ! deps_install_optional "$pm" "$package"; then
            _deps_warn "optional package $package not installed; the matching module stays hidden"
        fi
    done
    return 0
}

deps_install_optional() {
    local pm="$1"
    local package="$2"
    case "$pm" in
        pacman) deps_root pacman -S --needed --noconfirm "$package" >/dev/null 2>&1 ;;
        apt-get) deps_root apt-get install -y --no-install-recommends "$package" >/dev/null 2>&1 ;;
        dnf) deps_root dnf install -y "$package" >/dev/null 2>&1 ;;
        zypper) deps_root zypper --non-interactive install "$package" >/dev/null 2>&1 ;;
        *) return 1 ;;
    esac
}

# Install Rust 1.85+ through rustup when cargo is missing.
deps_ensure_rust() {
    local dry="${1:-0}"
    if command -v cargo >/dev/null 2>&1; then
        _deps_say "cargo found: $(cargo --version 2>/dev/null)"
        return 0
    fi
    if [ "$dry" -eq 1 ]; then
        _deps_say "would install Rust with rustup (https://sh.rustup.rs)"
        return 0
    fi
    if ! command -v curl >/dev/null 2>&1; then
        _deps_warn "cargo not found and curl is missing; install Rust 1.85+ first"
        return 1
    fi
    _deps_say "installing Rust with rustup"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --profile minimal || return 1
    # shellcheck disable=SC1091
    . "$HOME/.cargo/env"
}
