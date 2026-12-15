#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export TMPDIR="${CARGO_TARGET_DIR:?}/web-transaction${TX_JOB:-}"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
python3 -B oracle/check.py "$@"
