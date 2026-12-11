#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MIRRORED=0
if [[ "$ROOT" == "$HOME"/* ]]; then
  SRC="$ROOT"
else
  # OrbStack denies bind mounts of external volumes (/Volumes/*), so sync a
  # mirror under $HOME and build there. The cargo target volume persists.
  DEFAULT_MIRROR="$HOME/.cache/cookieshell-build"
  SRC="${COOKIESHELL_MIRROR:-$DEFAULT_MIRROR}"
  case "$SRC" in
    ""|"/"|"$HOME"|"$ROOT")
      echo "warning: ignoring COOKIESHELL_MIRROR='$SRC'; using $DEFAULT_MIRROR" >&2
      SRC="$DEFAULT_MIRROR"
      ;;
  esac
  MIRRORED=1
  mkdir -p "$SRC"
  rsync -a --checksum --delete --exclude target --exclude .git --exclude .superpowers \
    "$ROOT/" "$SRC/"
  echo "warning: dev.sh runs against a mirror; only Cargo.lock is synced back" >&2
fi
if ! docker image inspect cookieshell-dev >/dev/null 2>&1; then
  docker build -f "$SRC/scripts/dev.Dockerfile" -t cookieshell-dev "$SRC"
fi
RC=0
docker run --rm \
  -v "$SRC":/w -w /w \
  -v cookieshell-cargo-registry:/usr/local/cargo/registry \
  -v cookieshell-target:/w/target \
  cookieshell-dev cargo "$@" || RC=$?
if [[ "$MIRRORED" == 1 && -f "$SRC/Cargo.lock" ]]; then
  cmp -s "$SRC/Cargo.lock" "$ROOT/Cargo.lock" || cp "$SRC/Cargo.lock" "$ROOT/Cargo.lock"
fi
exit "$RC"
