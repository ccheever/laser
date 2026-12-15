#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
if [[ ${1:-} != build ]]; then : "${RUST_TREE:?}"; fi
export TMPDIR="$CARGO_TARGET_DIR/columns-check" CARGO_NET_OFFLINE=true
# Bare rustc drivers link Cargo release rlibs on both Linux and macOS.
export CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
ulimit -c 0
exec python3 -Bu oracle/check.py "$@"
