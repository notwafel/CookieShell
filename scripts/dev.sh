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
