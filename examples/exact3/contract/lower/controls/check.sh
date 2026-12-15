#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR"
mkdir -p "$TMPDIR"
python3 -B "$(dirname "$0")/oracle/check.py" "$@"
if [[ ${1:-} != "bench" && ${1:-} != "k-only" ]]; then
    python3 -B "$(dirname "$0")/oracle/supplement.py" "$@"
fi
