#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="${CARGO_TARGET_DIR:?}/pages-tmp"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
export PYTHONOPTIMIZE=0
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
exec python3 -B oracle/check.py "$@"
