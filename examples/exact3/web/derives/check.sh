#!/usr/bin/env bash
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
export TMPDIR="${CARGO_TARGET_DIR:?}/derives"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
python3 -B oracle/check.py "${1:-check}"
