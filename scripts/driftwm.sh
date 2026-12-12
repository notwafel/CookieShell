#!/usr/bin/env bash
# Managed edits of driftwm's config.toml: the cookieshell autostart entry and
# the SUPER+S keybinding. Sourced by scripts/install.sh; defines functions only.
#
# driftwm keeps autostart in a top-level `autostart = [...]` array and key
# bindings in `[keybindings]`. Every edit is backed up and re-validated as TOML
# (when python3 is available). A failed validation restores the backup and
# leaves the file exactly as it was.

KEYBIND_START='# >>> cookieshell keybind >>>'
KEYBIND_END='# <<< cookieshell keybind <<<'
KEYBIND_SECTION='[keybindings]'
LEGACY_START='# >>> cookieshell >>>'
LEGACY_END='# <<< cookieshell <<<'
LEGACY_KEYBIND='"mod+s" = "spawn cookieshell-settings"'

_dw_say() { printf '%s\n' "$*"; }
_dw_warn() { printf 'warning: %s\n' "$*" >&2; }

# Absolute path to the settings binary, so the keybinding needs no PATH.
_dw_keybind_line() {
    printf '"mod+s" = "spawn %s"\n' "$1"
}

# True when the file parses as TOML. No python3 means no check (exit 0).
driftwm_toml_ok() {
    local file="$1"
    command -v python3 >/dev/null 2>&1 || return 0
    python3 - "$file" >/dev/null 2>&1 <<'PY'
import sys

try:
    import tomllib
except ModuleNotFoundError:
    try:
        import tomli as tomllib
    except ModuleNotFoundError:
        # No TOML parser available; skip the check instead of failing.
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

# Edit the top-level `autostart` array. Modes: check (print present/absent),
# add and remove. Prints a status word on success; exits non-zero on failure.
_dw_autostart() {
    local file="$1"
    local mode="$2"
    local dest="$3"
    command -v python3 >/dev/null 2>&1 || return 1
    python3 - "$file" "$mode" "$dest" <<'PY'
import re
import sys

path, mode, dest = sys.argv[1], sys.argv[2], sys.argv[3]
quoted = '"' + dest.replace("\\", "\\\\").replace('"', '\\"') + '"'
with open(path, "r", encoding="utf-8", newline="") as handle:
    text = handle.read()

# Locate the top-level autostart assignment: it must precede the first table.
offset = 0
begin = None
in_table = False
for line in text.splitlines(keepends=True):
    stripped = line.lstrip()
    if stripped.startswith("["):
        in_table = True
    if not in_table and re.match(r"autostart\s*=", stripped):
        bracket = line.find("[", line.index("="))
        if bracket != -1:
            begin = offset + bracket
            break
    offset += len(line)


def array_end(text, pos):
    depth = 0
    quote = None
    i = pos
    while i < len(text):
        ch = text[i]
        if quote:
            if ch == "\\" and quote == '"':
                i += 2
                continue
            if ch == quote:
                quote = None
        elif ch in ('"', "'"):
            quote = ch
        elif ch == "#":
            newline = text.find("\n", i)
            i = len(text) if newline == -1 else newline
            continue
        elif ch == "[":
            depth += 1
        elif ch == "]":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return -1


if begin is None:
    if mode == "check":
        print("absent")
    elif mode == "add":
        if quoted in text:
            print("present")
        else:
            with open(path, "w", encoding="utf-8", newline="") as handle:
                handle.write("autostart = [" + quoted + "]\n\n" + text)
            print("added")
    elif mode == "remove":
        print("absent")
    else:
        sys.exit(2)
    sys.exit(0)

end = array_end(text, begin)
if end == -1:
    sys.exit(1)
inner = text[begin + 1 : end - 1]

if mode == "check":
    print("present" if quoted in inner else "absent")
elif mode == "add":
    if quoted in inner:
        print("present")
        sys.exit(0)
    stripped = inner.strip()
    if "\n" in inner:
        core = inner.rstrip()
        trailing = inner[len(core):]
        if not core or core.endswith(","):
            insert = "\n  " + quoted + ","
        else:
            insert = ",\n  " + quoted
        inner = core + insert + trailing
    elif not stripped:
        inner = quoted
    elif stripped.endswith(","):
        inner = inner + " " + quoted
    else:
        inner = inner + ", " + quoted
    with open(path, "w", encoding="utf-8", newline="") as handle:
        handle.write(text[: begin + 1] + inner + text[end - 1 :])
    print("added")
elif mode == "remove":
    if quoted not in inner:
        print("absent")
        sys.exit(0)
    pos = inner.find(quoted)
    before = inner[:pos]
    after = inner[pos + len(quoted):]
    if after.lstrip().startswith(","):
        after = after.lstrip()[1:]
    elif before.rstrip().endswith(","):
        before = before.rstrip()[:-1]
    inner = before + after
    with open(path, "w", encoding="utf-8", newline="") as handle:
        handle.write(text[: begin + 1] + inner + text[end - 1 :])
    print("removed")
else:
    sys.exit(2)
PY
}

# Top-level keys must precede the first [section]; prepend the key.
_dw_prepend_autostart() {
    local file="$1"
    local escaped="$2"
    local tmp="$file.tmp.$$"
    {
        printf 'autostart = ["%s"]\n\n' "$escaped"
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
    local line="$2"
    local tmp="$file.tmp.$$"
    if _dw_has "$file" "$KEYBIND_SECTION"; then
        awk -v section="$KEYBIND_SECTION" \
            -v s="$KEYBIND_START" -v l="$line" -v e="$KEYBIND_END" '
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
            "$KEYBIND_START" "$KEYBIND_SECTION" "$line" "$KEYBIND_END" >> "$file"
    fi
}

# True when the file still has an entry written by an older installer:
# the `exec-once` autostart block or the PATH-dependent keybinding.
_dw_has_legacy() {
    local file="$1"
    _dw_has "$file" "$LEGACY_START" && return 0
    _dw_has "$file" "$LEGACY_KEYBIND" && return 0
    grep -Eq '^[[:space:]]*exec-once[[:space:]]*=.*cookieshell' "$file" 2>/dev/null
}

# Drop the old exec-once block and the old PATH-dependent keybinding line.
_dw_remove_legacy() {
    local file="$1"
    local tmp="$file.tmp.$$"
    awk -v ls="$LEGACY_START" -v le="$LEGACY_END" -v old="$LEGACY_KEYBIND" '
        $0 == ls { skip = 1; next }
        $0 == le { skip = 0; next }
        skip     { next }
        $0 ~ /^[[:space:]]*exec-once[[:space:]]*=.*cookieshell/ { next }
        $0 == old { next }
        { print }
    ' "$file" > "$tmp"
    cat "$tmp" > "$file"
    rm -f "$tmp"
}

# Add the autostart entry and keybinding when missing, migrating entries left
# by older installers. Returns non-zero when an edit could not be rolled back.
driftwm_apply() {
    local file="$1"
    local dest="$2"
    local settings="$3"
    local dry="${4:-0}"
    local keybind
    local created=0
    local legacy=0
    local need_autostart
    local need_keybind
    local state
    local backup

    keybind="$(_dw_keybind_line "$settings")"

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

    if _dw_has_legacy "$file"; then
        legacy=1
    fi

    need_autostart=1
    if state="$(_dw_autostart "$file" check "$dest" 2>/dev/null)"; then
        [ "$state" = "present" ] && need_autostart=0
    elif _dw_has_key "$file" 'autostart'; then
        _dw_warn "$file already has an autostart key; install python3 to edit it"
        need_autostart=0
    fi

    need_keybind=1
    if _dw_has "$file" "$keybind"; then
        need_keybind=0
    elif _dw_has "$file" "$LEGACY_KEYBIND"; then
        # Removed and re-added below with the absolute settings path.
        need_keybind=1
    elif _dw_has_key "$file" '"mod\+s"'; then
        _dw_warn "$file already binds mod+s; not overwriting it"
        need_keybind=0
    fi

    if [ "$legacy" -eq 0 ] && [ "$need_autostart" -eq 0 ] && [ "$need_keybind" -eq 0 ]; then
        _dw_say "already configured: $file"
        return 0
    fi

    if [ "$dry" -eq 1 ]; then
        if [ "$legacy" -eq 1 ]; then
            _dw_say "would remove the old exec-once entry from $file"
        fi
        if [ "$need_autostart" -eq 1 ]; then
            _dw_say "would add the autostart entry to $file"
        fi
        if [ "$need_keybind" -eq 1 ]; then
            _dw_say "would add $keybind to $file"
        fi
        return 0
    fi

    if [ "$created" -eq 0 ]; then
        backup="$(driftwm_backup "$file")"
        _dw_say "backed up $file -> $backup"
    fi

    if [ "$legacy" -eq 1 ]; then
        _dw_remove_legacy "$file"
        _dw_say "removed the old cookieshell entries from $file"
    fi

    if [ "$need_autostart" -eq 1 ]; then
        if state="$(_dw_autostart "$file" add "$dest")"; then
            _dw_say "$state the autostart entry in $file"
        elif _dw_has_key "$file" 'autostart'; then
            _dw_warn "could not edit the autostart array in $file; add $dest by hand"
        else
            _dw_prepend_autostart "$file" "$(printf '%s' "$dest" | sed 's/\\/\\\\/g; s/"/\\"/g')"
            _dw_say "added the autostart entry to $file"
        fi
    fi

    if [ "$need_keybind" -eq 1 ]; then
        _dw_remove_keybind "$file"
        _dw_insert_keybind "$file" "$keybind"
        _dw_say "added $keybind to $file"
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

# Remove our autostart entry and keybinding block, keeping every other line.
driftwm_remove() {
    local file="$1"
    local dest="$2"
    local dry="${3:-0}"
    local backup
    local tmp
    local state
    [ -f "$file" ] || return 0

    state=""
    if command -v python3 >/dev/null 2>&1; then
        state="$(_dw_autostart "$file" check "$dest" 2>/dev/null || true)"
    fi
    if [ "$state" != "present" ] && ! _dw_has "$file" "$KEYBIND_START" &&
        ! _dw_has_legacy "$file"; then
        return 0
    fi
    if [ "$state" != "present" ] && _dw_has_key "$file" 'autostart'; then
        _dw_warn "could not read the autostart array in $file; remove $dest by hand"
    fi
    if [ "$dry" -eq 1 ]; then
        _dw_say "would remove the cookieshell entries from $file"
        return 0
    fi

    backup="$(driftwm_backup "$file")"
    _dw_say "backed up $file -> $backup"

    if _dw_has_legacy "$file"; then
        _dw_remove_legacy "$file"
        _dw_say "removed the old cookieshell entries from $file"
    fi

    if [ "$state" = "present" ]; then
        if _dw_autostart "$file" remove "$dest" >/dev/null; then
            _dw_say "removed the autostart entry from $file"
        else
            _dw_warn "could not edit the autostart array in $file; remove $dest by hand"
        fi
    fi

    if _dw_has "$file" "$KEYBIND_START"; then
        tmp="$file.tmp.$$"
        awk -v ks="$KEYBIND_START" -v ke="$KEYBIND_END" '
            $0 == ks { skip = 1; next }
            $0 == ke { skip = 0; next }
            !skip    { print }
        ' "$file" > "$tmp"
        cat "$tmp" > "$file"
        rm -f "$tmp"
    fi

    if ! driftwm_toml_ok "$file"; then
        cat "$backup" > "$file"
        _dw_warn "the removal made $file invalid; restored $backup"
        return 1
    fi
    _dw_say "removed the cookieshell entries from $file"
    return 0
}
