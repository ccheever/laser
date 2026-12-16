#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
group="$(basename "$PWD")"
cd ..
export TMPDIR="$CARGO_TARGET_DIR/android_hybrid/groups/$group"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ "${1:-}" == audit ]]; then
    python3 window/oracle/provenance.py refresh
    shift
fi
if [[ "${1:-check}" == check ]]; then
    python3 window/oracle/provenance.py
    quick="$PWD/window/oracle/quick.py"
    (cd "$TMPDIR" && python3 "$quick")
fi
python3 oracle/group.py "$group" "$@"
