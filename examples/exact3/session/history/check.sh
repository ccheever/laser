#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
target=${CARGO_TARGET_DIR:-}
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
if [[ "${1:-}" == parity ]]; then exec python3 oracle/audit.py; fi
if [[ "${1:-}" == joined ]]; then exec python3 oracle/join.py; fi
exec python3 oracle/run.py "$@"
