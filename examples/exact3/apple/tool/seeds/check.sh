#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    target="${CARGO_TARGET_DIR:-}"
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export TMPDIR="$CARGO_TARGET_DIR/at_seeds"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
