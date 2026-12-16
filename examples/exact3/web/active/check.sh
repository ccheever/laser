#!/usr/bin/env bash
set -euo pipefail
# ASan redzones around the maximum Markdown replay need a larger test stack.
ulimit -S -s 32768
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
mkdir -p "$CARGO_TARGET_DIR/web_active" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR/web_active"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B oracle/check.py "$@"
