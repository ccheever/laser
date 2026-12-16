#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CARGO_PROFILE_RELEASE_LTO=false
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="$CARGO_TARGET_DIR/web_modules"
case "${1:-}" in
    recheck|bench|message-bench) export TMPDIR="$TMPDIR/run-$1" ;;
esac
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_NET_OFFLINE=true
exec python3 -B oracle/check.py "$@"
