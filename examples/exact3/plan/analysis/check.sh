#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
export PA_RUSTC="${RUSTC:-rustc}"
exec python3 "$(dirname "$0")/oracle/run.py" "$@"
