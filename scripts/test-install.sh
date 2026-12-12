#!/usr/bin/env bash
# Tests for scripts/install.sh and its helpers. No Wayland or package manager
# needed: the installer runs with --no-build --no-deps against fake binaries.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok   %s\n' "$1"; }
bad() { fail=$((fail + 1)); printf 'FAIL %s\n' "$1" >&2; }

check() {
    name="$1"
    shift
    if "$@" >/dev/null 2>&1; then ok "$name"; else bad "$name"; fi
}

check_count() {
    name="$1"
    expected="$2"
    pattern="$3"
    file="$4"
    actual="$(grep -Fxc -- "$pattern" "$file" 2>/dev/null || true)"
    actual="${actual:-0}"
    if [ "$actual" -eq "$expected" ]; then
        ok "$name"
    else
        bad "$name (expected $expected, got $actual)"
    fi
}

check_absent() {
    name="$1"
    file="$2"
    if [ ! -e "$file" ]; then ok "$name"; else bad "$name ($file exists)"; fi
}

# shellcheck disable=SC1091
. "$root/scripts/driftwm.sh"
# shellcheck disable=SC1091
. "$root/scripts/deps.sh"

dest="/opt/bin/cookieshell"
settings="/opt/bin/cookieshell-settings"
keybind='"mod+s" = "spawn /opt/bin/cookieshell-settings"'

# --- driftwm.sh: create, idempotency, preservation -------------------------

dw="$tmp/new.toml"
driftwm_apply "$dw" "$dest" "$settings" 0 >/dev/null
check_count "creates the autostart entry" 1 "autostart = [\"$dest\"]" "$dw"
check_count "creates the keybinding line" 1 "$keybind" "$dw"
check_count "creates the keybindings section" 1 "$KEYBIND_SECTION" "$dw"
check "the created file is valid TOML" driftwm_toml_ok "$dw"

driftwm_apply "$dw" "$dest" "$settings" 0 >/dev/null
check_count "rerun keeps one autostart entry" 1 "autostart = [\"$dest\"]" "$dw"
check_count "rerun keeps one keybinding line" 1 "$keybind" "$dw"
if compgen -G "$dw.bak-*" >/dev/null; then
    bad "rerun creates no backup"
else
    ok "rerun creates no backup"
fi

dw2="$tmp/existing.toml"
printf 'autostart = ["waybar"]\n\n[keybindings]\n"mod+q" = "quit"\n\n[bar]\nheight = 30\n' >"$dw2"
driftwm_apply "$dw2" "$dest" "$settings" 0 >/dev/null
check_count "existing section is reused" 1 "$KEYBIND_SECTION" "$dw2"
check "existing keybinding is kept" grep -Fqx -- '"mod+q" = "quit"' "$dw2"
check "existing section is kept" grep -Fqx -- 'height = 30' "$dw2"
check "the existing autostart is kept" grep -Fq -- '"waybar"' "$dw2"
check "the new autostart is added to the array" grep -Fq -- "\"$dest\"" "$dw2"
check_count "the autostart key is not duplicated" 1 "autostart = [\"waybar\", \"$dest\"]" "$dw2"
check "the file is still valid TOML" driftwm_toml_ok "$dw2"
if awk -v l="$keybind" '
    /^\[keybindings\]$/ { header = NR }
    $0 == l { line = NR }
    END { exit !(header && line > header) }
' "$dw2"; then
    ok "the keybinding lands inside [keybindings]"
else
    bad "the keybinding lands inside [keybindings]"
fi

dw2b="$tmp/multiline.toml"
printf 'autostart = [\n  "waybar",\n]\n' >"$dw2b"
driftwm_apply "$dw2b" "$dest" "$settings" 0 >/dev/null
check "a multi-line array keeps its entries" grep -Fq -- '"waybar"' "$dw2b"
check "a multi-line array gets the new entry" grep -Fq -- "\"$dest\"" "$dw2b"
check "a multi-line array stays valid" driftwm_toml_ok "$dw2b"

dw2c="$tmp/empty-array.toml"
printf 'autostart = []\n' >"$dw2c"
driftwm_apply "$dw2c" "$dest" "$settings" 0 >/dev/null
check_count "an empty array is filled" 1 "autostart = [\"$dest\"]" "$dw2c"
check "the filled array is valid" driftwm_toml_ok "$dw2c"

dw3="$tmp/no-newline.toml"
printf '[bar]\nheight = 30' >"$dw3"
driftwm_apply "$dw3" "$dest" "$settings" 0 >/dev/null
check "a file without a trailing newline stays valid" driftwm_toml_ok "$dw3"
check "the last line is preserved" grep -Fqx -- 'height = 30' "$dw3"
if awk -v m="autostart = [\"$dest\"]" '
    /^\[/ && !section { section = NR }
    $0 == m { marker = NR }
    END { exit !(marker && section && marker < section) }
' "$dw3"; then
    ok "the autostart lands before the first section"
else
    bad "the autostart lands before the first section"
fi

dw3c="$tmp/existing-mod-s.toml"
printf '[keybindings]\n"mod+s" = "spawn other"\n' >"$dw3c"
driftwm_apply "$dw3c" "$dest" "$settings" 0 >/dev/null 2>&1
check "an existing mod+s is kept" grep -Fqx -- '"mod+s" = "spawn other"' "$dw3c"
check "an existing mod+s is not overwritten" bash -c \
    "[ \"\$(grep -Fxc -- '$keybind' '$dw3c')\" -eq 0 ]"
check "the autostart is still added" grep -Fqx -- "autostart = [\"$dest\"]" "$dw3c"

dw4="$tmp/dry.toml"
printf '[bar]\nheight = 30\n' >"$dw4"
cp "$dw4" "$tmp/dry.before"
driftwm_apply "$dw4" "$dest" "$settings" 1 >/dev/null
check "dry-run changes nothing" cmp -s "$dw4" "$tmp/dry.before"

if python3 -c 'import tomllib' >/dev/null 2>&1 || python3 -c 'import tomli' >/dev/null 2>&1; then
    dw5="$tmp/invalid.toml"
    printf '[bar\nheight = 30\n' >"$dw5"
    cp "$dw5" "$tmp/invalid.before"
    if driftwm_apply "$dw5" "$dest" "$settings" 0 >/dev/null 2>&1; then
        bad "an invalid file is refused"
    else
        ok "an invalid file is refused"
    fi
    check "an invalid file is left untouched" cmp -s "$dw5" "$tmp/invalid.before"
else
    printf 'skip invalid-TOML test (no TOML parser)\n'
fi

dw6="$tmp/target.toml"
dw6link="$tmp/link.toml"
printf '[bar]\nheight = 30\n' >"$dw6"
ln -s "$dw6" "$dw6link"
driftwm_apply "$dw6link" "$dest" "$settings" 0 >/dev/null
if [ -L "$dw6link" ]; then ok "a symlinked config stays a symlink"; else bad "a symlinked config stays a symlink"; fi
check "the symlink target gets the entries" grep -Fqx -- "autostart = [\"$dest\"]" "$dw6"

dw7="$tmp/remove-new.toml"
driftwm_apply "$dw7" "$dest" "$settings" 0 >/dev/null
driftwm_remove "$dw7" "$dest" 0 >/dev/null
check "remove drops our keybinding line" bash -c "! grep -Fqx -- '$keybind' '$dw7'"
check "remove drops our section when we added it" bash -c "! grep -Fqx -- '$KEYBIND_SECTION' '$dw7'"
check "remove drops our autostart entry" bash -c "! grep -Fq -- '\"$dest\"' '$dw7'"
check "the removed file is valid" driftwm_toml_ok "$dw7"

dw8="$tmp/remove-existing.toml"
printf 'autostart = ["waybar"]\n\n[keybindings]\n"mod+q" = "quit"\n' >"$dw8"
driftwm_apply "$dw8" "$dest" "$settings" 0 >/dev/null
driftwm_remove "$dw8" "$dest" 0 >/dev/null
check "remove keeps the user keybinding" grep -Fqx -- '"mod+q" = "quit"' "$dw8"
check "remove keeps the user section" grep -Fqx -- "$KEYBIND_SECTION" "$dw8"
check "remove keeps the user autostart" grep -Fqx -- 'autostart = ["waybar"]' "$dw8"
check "remove keeps the file valid" driftwm_toml_ok "$dw8"

dw9="$tmp/legacy.toml"
printf '# >>> cookieshell >>>\nexec-once = "/home/user/.local/bin/cookieshell"\n# <<< cookieshell <<<\n\n[keybindings]\n"mod+s" = "spawn cookieshell-settings"\n' >"$dw9"
driftwm_apply "$dw9" "$dest" "$settings" 0 >/dev/null
check "the old exec-once entry is removed" bash -c "! grep -Fq -- 'exec-once' '$dw9'"
check "the old marker block is removed" bash -c "! grep -Fqx -- '$LEGACY_START' '$dw9'"
check "the new autostart is added" grep -Fqx -- "autostart = [\"$dest\"]" "$dw9"
check "the old keybinding is replaced" grep -Fqx -- "$keybind" "$dw9"
check "the migrated file is valid" driftwm_toml_ok "$dw9"

dw10="$tmp/legacy-remove.toml"
printf '# >>> cookieshell >>>\nexec-once = "/home/user/.local/bin/cookieshell"\n# <<< cookieshell <<<\n\n[keybindings]\n"mod+s" = "spawn cookieshell-settings"\n' >"$dw10"
driftwm_remove "$dw10" "$dest" 0 >/dev/null
check "remove cleans a legacy exec-once entry" bash -c "! grep -Fq -- 'exec-once' '$dw10'"
check "remove cleans a legacy keybinding" bash -c "! grep -Fq -- 'cookieshell-settings' '$dw10'"
check "the cleaned legacy file is valid" driftwm_toml_ok "$dw10"

# --- deps.sh: driftwm install planning -------------------------------------

if deps_driftwm_required pacman | grep -qx git; then
    ok "driftwm build deps include git"
else
    bad "driftwm build deps include git"
fi
if deps_driftwm_required apt-get | grep -qx libwayland-dev; then
    ok "driftwm build deps include wayland headers"
else
    bad "driftwm build deps include wayland headers"
fi
if deps_install_driftwm pacman 1 | grep -q "would install driftwm"; then
    ok "dry-run plans a driftwm install"
else
    bad "dry-run plans a driftwm install"
fi

mkdir -p "$tmp/fakebin"
printf '#!/bin/sh\n' >"$tmp/fakebin/driftwm"
chmod +x "$tmp/fakebin/driftwm"
if PATH="$tmp/fakebin:$PATH" deps_install_driftwm pacman 0 | grep -q "driftwm found"; then
    ok "an installed driftwm is detected"
else
    bad "an installed driftwm is detected"
fi

mkdir -p "$tmp/aurbin"
printf '#!/bin/sh\nprintf "yay %%s\\n" "$*" >"%s"\n' "$tmp/yay.called" \
    >"$tmp/aurbin/yay"
chmod +x "$tmp/aurbin/yay"
if PATH="$tmp/aurbin:$PATH" deps_install_driftwm pacman 0 >/dev/null 2>&1 &&
    grep -q "^yay -S --needed --noconfirm driftwm$" "$tmp/yay.called"; then
    ok "Arch uses the AUR helper"
else
    bad "Arch uses the AUR helper"
fi

printf '#!/bin/sh\necho "cargo 1.88.0 (000000000 2025-01-01)"\n' >"$tmp/fakebin/cargo"
chmod +x "$tmp/fakebin/cargo"
if PATH="$tmp/fakebin:$PATH" deps_ensure_rust 0 | grep -q "cargo found"; then
    ok "a recent cargo is accepted"
else
    bad "a recent cargo is accepted"
fi
printf '#!/bin/sh\necho "cargo 1.75.0 (000000000 2024-01-01)"\n' >"$tmp/fakebin/cargo"
if PATH="$tmp/fakebin:$PATH" deps_ensure_rust 1 | grep -q "would install Rust"; then
    ok "an old cargo triggers rustup"
else
    bad "an old cargo triggers rustup"
fi
rm -f "$tmp/fakebin/cargo"

# --- install.sh end to end --------------------------------------------------

fake_repo="$tmp/repo"
mkdir -p "$fake_repo/scripts" "$fake_repo/target/release" "$tmp/home"
printf '[package]\nname = "fake"\nversion = "0.0.0"\nedition = "2024"\n' \
    >"$fake_repo/Cargo.toml"
cp "$root/scripts/install.sh" "$root/scripts/driftwm.sh" "$root/scripts/deps.sh" \
    "$fake_repo/scripts/"
for bin in cookieshell cookieshell-settings; do
    printf '#!/bin/sh\necho "doctor ok"\n' >"$fake_repo/target/release/$bin"
    chmod +x "$fake_repo/target/release/$bin"
done

install_cmd() {
    local home="$1"
    shift
    HOME="$home" XDG_CONFIG_HOME="" "$fake_repo/scripts/install.sh" \
        --no-build --no-deps --prefix "$tmp/prefix" "$@"
}

home="$tmp/home"
if install_cmd "$home" >"$tmp/install.log" 2>&1; then
    ok "install completes"
else
    bad "install completes"
    sed 's/^/    /' "$tmp/install.log" >&2
fi
check "installs cookieshell" test -x "$tmp/prefix/bin/cookieshell"
check "installs cookieshell-settings" test -x "$tmp/prefix/bin/cookieshell-settings"
check "writes the cookieshell config" test -f "$home/.config/cookieshell/config.toml"
dw_cfg="$home/.config/driftwm/config.toml"
check "writes the driftwm config" test -f "$dw_cfg"
check "adds the autostart" grep -Fqx -- "autostart = [\"$tmp/prefix/bin/cookieshell\"]" "$dw_cfg"
check "adds the keybinding" grep -Fqx -- "\"mod+s\" = \"spawn $tmp/prefix/bin/cookieshell-settings\"" "$dw_cfg"
check "the driftwm config is valid" driftwm_toml_ok "$dw_cfg"

install_cmd "$home" >"$tmp/install2.log" 2>&1 || bad "second install completes"
check_count "second install adds no duplicate entry" 1 "autostart = [\"$tmp/prefix/bin/cookieshell\"]" "$dw_cfg"
check_count "second install adds no duplicate keybinding" 1 "\"mod+s\" = \"spawn $tmp/prefix/bin/cookieshell-settings\"" "$dw_cfg"

home2="$tmp/home2"
mkdir -p "$home2/.config/driftwm"
printf 'autostart = ["waybar"]\n\n[keybindings]\n"mod+q" = "quit"\n\n[bar]\nheight = 30\n' \
    >"$home2/.config/driftwm/config.toml"
install_cmd "$home2" >"$tmp/install3.log" 2>&1 || bad "install over an existing config"
dw_cfg2="$home2/.config/driftwm/config.toml"
check "existing driftwm keys survive" grep -Fqx -- '"mod+q" = "quit"' "$dw_cfg2"
check "existing driftwm sections survive" grep -Fqx -- 'height = 30' "$dw_cfg2"
check "existing autostart survives" grep -Fq -- '"waybar"' "$dw_cfg2"
check "existing config keeps one section" grep -Fqx -- "$KEYBIND_SECTION" "$dw_cfg2"
check "existing config is valid" driftwm_toml_ok "$dw_cfg2"

home3="$tmp/home3"
mkdir -p "$home3"
if HOME="$home3" XDG_CONFIG_HOME="" "$fake_repo/scripts/install.sh" \
    --no-build --no-deps --dry-run --prefix "$tmp/prefix-dry" >"$tmp/dry.log" 2>&1; then
    ok "dry-run install completes"
else
    bad "dry-run install completes"
fi
check_absent "dry-run installs no binary" "$tmp/prefix-dry/bin/cookieshell"
check_absent "dry-run writes no config" "$home3/.config/cookieshell/config.toml"
check_absent "dry-run writes no driftwm config" "$home3/.config/driftwm/config.toml"

if install_cmd "$home" --uninstall >"$tmp/uninstall.log" 2>&1; then
    ok "uninstall completes"
else
    bad "uninstall completes"
fi
check_absent "uninstall removes cookieshell" "$tmp/prefix/bin/cookieshell"
check_absent "uninstall removes cookieshell-settings" "$tmp/prefix/bin/cookieshell-settings"
if grep -Fqx -- "\"mod+s\" = \"spawn $tmp/prefix/bin/cookieshell-settings\"" "$dw_cfg" 2>/dev/null; then
    bad "uninstall removes our keybinding"
else
    ok "uninstall removes our keybinding"
fi
if grep -Fq -- "$tmp/prefix/bin/cookieshell" "$dw_cfg" 2>/dev/null; then
    bad "uninstall removes our autostart"
else
    ok "uninstall removes our autostart"
fi
check "uninstall keeps the cookieshell config" test -f "$home/.config/cookieshell/config.toml"

if install_cmd "$home" --uninstall --purge >"$tmp/purge.log" 2>&1; then
    ok "purge completes"
else
    bad "purge completes"
fi
check_absent "purge removes the cookieshell config" "$home/.config/cookieshell/config.toml"

printf '\n%d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
