#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/web_events.XXXXXXXX")"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/web_events"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
if [[ -z "$RUST_TREE" ]]; then unset RUST_TREE; fi
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=2
unset EXACT_BLESS EXACT_ROOT_RECORD EVENT_ANSWER EVENT_BYPASS EVENT_CALLS
# The harvest and direct stages explicitly build again with audit enabled.
unset EXACT_CONTROL_AUDIT
exec python3 -B oracle/check.py "$@"
