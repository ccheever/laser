#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
# A standalone checkout can use the shared environment without lane paths.
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    if [[ -n ${TMPDIR:-} ]]; then
        CARGO_TARGET_DIR=$(mktemp -d "${TMPDIR%/}/cp_display.XXXXXXXX")
    else
        CARGO_TARGET_DIR=$(mktemp -d)
    fi
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
if [[ -z ${RUST_TREE:-} && -z ${LANE_ROOT:-} && -n ${EXACT3_BASE:-} ]]; then
    export RUST_TREE="$EXACT3_BASE"
fi
exec python3 -B oracle/check.py "$@"
