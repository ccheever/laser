#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" && -r "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/websources${KMUTATE_ROOT:+-mutation}"
if [[ "${1:-}" == bench ]]; then export TMPDIR="$TMPDIR-bench"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true BUN_CONFIG_NO_INSTALL=1
if [[ "${1:-}" == mutations ]]; then
    shift
    exec python3 -B oracle/mutate.py "$@"
fi
exec python3 -B oracle/check.py "$@"
