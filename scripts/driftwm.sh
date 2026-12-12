#!/usr/bin/env bash
# Managed edits of driftwm's config.toml: the cookieshell autostart block and
# the SUPER+S keybinding. Sourced by scripts/install.sh; defines functions only.
#
# Driftwm's config syntax differs between versions, so every edit is backed up
# and re-validated as TOML (when python3 is available). A failed validation
# restores the backup and leaves the file exactly as it was.

DRIFTWM_START='# >>> cookieshell >>>'
DRIFTWM_END='# <<< cookieshell <<<'
KEYBIND_START='# >>> cookieshell keybind >>>'
KEYBIND_END='# <<< cookieshell keybind <<<'
KEYBIND_SECTION='[keybindings]'
KEYBIND_LINE='"mod+s" = "spawn cookieshell-settings"'

_dw_say() { printf '%s\n' "$*"; }
_dw_warn() { printf 'warning: %s\n' "$*" >&2; }

# True when the file parses as TOML. No python3 means no check (exit 0).
driftwm_toml_ok() {
    local file="$1"
    command -v python3 >/dev/null 2>&1 || return 0
    python3 - "$file" >/dev/null 2>&1 <<'PY'
import sys

try:
    import tomllib
except ModuleNotFoundError:
    # Python < 3.11 has no TOML parser; skip the check instead of failing.
    sys.exit(0)

with open(sys.argv[1], "rb") as handle:
    tomllib.load(handle)
PY
}

# Copy the file beside itself and print the backup path.
driftwm_backup() {
    local file="$1"
    local backup
    backup="$file.bak-$(date +%Y%m%d-%H%M%S)"
    if [ -e "$backup" ]; then
        backup="$backup-$$"
    fi
    cp -p "$file" "$backup"
    printf '%s\n' "$backup"
}

_dw_has() {
    local file="$1"
    local pattern="$2"
    grep -Fqx "$pattern" "$file" 2>/dev/null
}

# True when a key is already assigned anywhere in the file.
_dw_has_key() {
    local file="$1"
    local key="$2"
    grep -Eq "^[[:space:]]*${key}[[:space:]]*=" "$file" 2>/dev/null
}

_dw_toml_escape() {
    printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g'
}

# Top-level keys must precede the first [section]; prepend the block.
_dw_prepend_autostart() {
    local file="$1"
    local escaped="$2"
    local tmp="$file.tmp.$$"
    {
        printf '%s\n' "$DRIFTWM_START"
        printf 'exec-once = "%s"\n' "$escaped"
        printf '%s\n\n' "$DRIFTWM_END"
        cat "$file"
    } > "$tmp"
    cat "$tmp" > "$file"
    rm -f "$tmp"
}

# Drop our keybinding marker block (header included when we added it).
_dw_remove_keybind() {
    local file="$1"
    _dw_has "$file" "$KEYBIND_START" || return 0
    local tmp="$file.tmp.$$"
    awk -v s="$KEYBIND_START" -v e="$KEYBIND_END" '
        $0 == s { skip = 1; next }
        $0 == e { skip = 0; next }
        !skip   { print }
    ' "$file" > "$tmp"
    cat "$tmp" > "$file"
    rm -f "$tmp"
}

# Insert the keybinding after an existing [keybindings] header, or append a
# marked section when the file has none.
_dw_insert_keybind() {
    local file="$1"
    local tmp="$file.tmp.$$"
    if _dw_has "$file" "$KEYBIND_SECTION"; then
        awk -v section="$KEYBIND_SECTION" \
            -v s="$KEYBIND_START" -v l="$KEYBIND_LINE" -v e="$KEYBIND_END" '
            { print }
            !done && $0 == section {
                print s
                print l
                print e
                done = 1
            }
        ' "$file" > "$tmp"
        cat "$tmp" > "$file"
        rm -f "$tmp"
    else
        printf '\n%s\n%s\n%s\n%s\n' \
            "$KEYBIND_START" "$KEYBIND_SECTION" "$KEYBIND_LINE" "$KEYBIND_END" >> "$file"
    fi
}

# Add the autostart block and keybinding when missing. Returns non-zero when a
# failed edit could not be rolled back cleanly.
driftwm_apply() {
    local file="$1"
    local dest="$2"
    local dry="${3:-0}"
    local created=0
    local need_autostart
    local need_keybind
    local backup

    if [ ! -e "$file" ]; then
        if [ "$dry" -eq 1 ]; then
            _dw_say "would create $file with the cookieshell autostart and keybinding"
            return 0
        fi
        mkdir -p "$(dirname "$file")"
        : > "$file"
        created=1
        _dw_say "created $file"
    fi

    if ! driftwm_toml_ok "$file"; then
        _dw_warn "$file is not valid TOML; left untouched"
        return 1
    fi

    need_autostart=1
    if _dw_has "$file" "$DRIFTWM_START"; then
        need_autostart=0
    elif _dw_has_key "$file" 'exec-once'; then
        _dw_warn "$file already has an exec-once key; not adding the cookieshell autostart"
        need_autostart=0
    fi
    need_keybind=1
    if _dw_has "$file" "$KEYBIND_LINE"; then
        need_keybind=0
    elif _dw_has_key "$file" '"mod\+s"'; then
        _dw_warn "$file already binds mod+s; not overwriting it"
        need_keybind=0
    fi

    if [ "$need_autostart" -eq 0 ] && [ "$need_keybind" -eq 0 ]; then
        _dw_say "already configured: $file"
        return 0
    fi

    if [ "$dry" -eq 1 ]; then
        if [ "$need_autostart" -eq 1 ]; then
            _dw_say "would add the autostart block to $file"
        fi
        if [ "$need_keybind" -eq 1 ]; then
            _dw_say "would add $KEYBIND_LINE to $file"
        fi
        return 0
    fi

    if [ "$created" -eq 0 ]; then
        backup="$(driftwm_backup "$file")"
        _dw_say "backed up $file -> $backup"
    fi

    if [ "$need_autostart" -eq 1 ]; then
        _dw_prepend_autostart "$file" "$(_dw_toml_escape "$dest")"
        _dw_say "added the autostart block to $file"
    fi

    if [ "$need_keybind" -eq 1 ]; then
        _dw_remove_keybind "$file"
        _dw_insert_keybind "$file"
        _dw_say "added $KEYBIND_LINE to $file"
    fi

    if ! driftwm_toml_ok "$file"; then
        if [ "$created" -eq 0 ]; then
            cat "$backup" > "$file"
            _dw_warn "the edit made $file invalid; restored $backup"
        else
            rm -f "$file"
            _dw_warn "the edit made $file invalid; removed the new file"
        fi
        return 1
    fi
    return 0
}

# Remove our autostart and keybinding blocks, keeping every other line.
driftwm_remove() {
    local file="$1"
    local dry="${2:-0}"
    local backup
    local tmp
    [ -f "$file" ] || return 0
    if ! _dw_has "$file" "$DRIFTWM_START" && ! _dw_has "$file" "$KEYBIND_START"; then
        return 0
    fi
    if [ "$dry" -eq 1 ]; then
        _dw_say "would remove the cookieshell entries from $file"
        return 0
    fi

    backup="$(driftwm_backup "$file")"
    _dw_say "backed up $file -> $backup"
    tmp="$file.tmp.$$"
    awk -v s="$DRIFTWM_START" -v e="$DRIFTWM_END" \
        -v ks="$KEYBIND_START" -v ke="$KEYBIND_END" '
        $0 == s || $0 == ks { skip = 1; next }
        $0 == e || $0 == ke { skip = 0; next }
        !skip               { print }
    ' "$file" > "$tmp"
    cat "$tmp" > "$file"
    rm -f "$tmp"

    if ! driftwm_toml_ok "$file"; then
        cat "$backup" > "$file"
        _dw_warn "the removal made $file invalid; restored $backup"
        return 1
    fi
    _dw_say "removed the cookieshell entries from $file"
    return 0
}
