#!/usr/bin/env bash
set -eu
export CARGO_PROFILE_RELEASE_LTO=false
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?Set CARGO_TARGET_DIR to a build directory outside the sources}"
mkdir -p "$CARGO_TARGET_DIR/delivery/tmp"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR/delivery/tmp"
exec python3 -B oracle/check.py "$@"
