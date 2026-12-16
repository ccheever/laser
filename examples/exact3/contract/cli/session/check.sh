#!/usr/bin/env bash
set -eu
if [[ "${1:-}" != "--k-only" ]]; then : "${RUST_TREE:?}"; fi
: "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
if [[ "${1:-}" == "--control" ]]; then
    exec python3 -u oracle/adapter/control.py
fi
exec python3 -u oracle/check.py "$@"
