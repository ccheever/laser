#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export TMPDIR="${CARGO_TARGET_DIR:?}/web-transaction${TX_JOB:-}"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
if [[ ${1:-} == integrated ]]; then
    python3 -B oracle/check.py build
    TX_TIMING=1 python3 -B oracle/integrated.py
else
    python3 -B oracle/check.py "$@"
fi
