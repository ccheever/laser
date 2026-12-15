#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
export CARGO_NET_OFFLINE=true
export TMPDIR="${SYMBOL_WORK:-$CARGO_TARGET_DIR/symbols/job}"
mkdir -p "$TMPDIR"
if [[ ${1:-} == join ]]; then exec python3 -B oracle/join.py; fi
exec python3 -B oracle/check.py "$@"
