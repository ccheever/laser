#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/web_events"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=2
unset EXACT_BLESS EXACT_ROOT_RECORD EXACT_CONTROL_AUDIT
exec python3 -B oracle/check.py "$@"
