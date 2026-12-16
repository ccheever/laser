#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
for key in RUST_TREE CARGO_TARGET_DIR LASER_CACHE_DIR LASER LASER_LEAN_CHECK; do
    if [[ -n ${!key:-} && ${!key} != /* && ${!key} == */* ]]; then
        export "$key=$PWD/${!key}"
    fi
done
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/android-session-check"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
exec python3 oracle/check.py "$@"
