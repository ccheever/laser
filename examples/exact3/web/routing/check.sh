#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${K_PIN:?}" "${EXACT3_PIN:?}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="${WEB_ROUTING_WORK:-$CARGO_TARGET_DIR/web_routing_suite}"
export CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
export TMPDIR="$(cd "$TMPDIR" && pwd -P)"
mode=${1:-check}
if [[ "$mode" == sweep ]]; then
    shift
    exec python3 -B oracle/sweep.py "$@"
fi
if [[ "$mode" == check ]]; then
    result=0
    python3 -B oracle/check.py check || result=$?
    python3 -B oracle/check.py siblings || result=$?
    exit "$result"
fi
python3 -B oracle/check.py "$mode"
