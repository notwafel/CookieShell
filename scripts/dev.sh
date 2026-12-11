#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
if [[ "$ROOT" == "$HOME"/* ]]; then
  SRC="$ROOT"
else
  # OrbStack denies bind mounts of external volumes (/Volumes/*), so sync a
  # mirror under $HOME and build there. The cargo target volume persists.
  SRC="${COOKIESHELL_MIRROR:-$HOME/.cache/cookieshell-build}"
  mkdir -p "$SRC"
  rsync -a --delete --exclude target --exclude .git --exclude .superpowers "$ROOT/" "$SRC/"
fi
if ! docker image inspect cookieshell-dev >/dev/null 2>&1; then
  docker build -f "$ROOT/scripts/dev.Dockerfile" -t cookieshell-dev "$ROOT"
fi
exec docker run --rm \
  -v "$SRC":/w -w /w \
  -v cookieshell-cargo-registry:/usr/local/cargo/registry \
  -v cookieshell-target:/w/target \
  cookieshell-dev cargo "$@"
