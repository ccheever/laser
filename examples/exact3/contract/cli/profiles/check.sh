#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/profiles"
mkdir -p "$TMPDIR"
python3 -u oracle/check.py "$@"
if [ "$#" -eq 0 ]; then
    python3 -u oracle/wake.py
    python3 -u oracle/cases.py
    python3 -u oracle/negative.py
    python3 -u oracle/audit.py
    python3 -u oracle/confirm.py
    python3 -u oracle/integrate.py stock
    python3 -u oracle/integrate.py adapter
    python3 -u oracle/report.py
fi
